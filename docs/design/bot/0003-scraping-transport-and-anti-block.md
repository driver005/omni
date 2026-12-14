# Design Doc 0003 — Scraping transport, rate limit and anti-block

Author: Adrian Fernandez
Created: 2026-12-14
Status: Accepted
Reviewers: —

## Objective

One HTTP stack for every Kleinanzeigen call the bot makes: the Android app JSON API and the
public site HTML. The stack carries a browser fingerprint, a fixed politeness budget and a block
ladder, so an unfriendly upstream answer is detected and surfaced instead of retried blindly.

## Background

The site now answers HTML search pages with 403 or with a 200 page that lacks the `srchresult`
container when the egress is not German or the request looks automated. The reference Python
scraper avoids that wall by reading `https://api.kleinanzeigen.de/api` with the Android app's
client credential. The API answers the same ads as JSON, including the full listing object that
the HTML page only exposes through markup.

HTML is still needed for the one block the API does not serve: similar ads read the
`www.kleinanzeigen.de` listing page through the same client and the same ladder. Batch details and
every other listing endpoint use the API.

## Goals

- One `ScrapeClient` in `src/scrape/client.rs` for HTML and JSON, with one retry policy.
- A Chrome 149 TLS/HTTP fingerprint (`wreq` plus `wreq-util`) and `Accept-Language: de-DE`.
- A request delay derived from `SCRAPER_RPS`, applied before every attempt.
- A block ladder that distinguishes blocks, server errors, transport errors and other 4xx.
- A pause after repeated blocks that short-circuits later calls without touching the wire.
- Fixed proxy support and an optional validated free-proxy pool, with rotation per exit.

## Non-goals

- Solving interactive challenges, captchas or JS proofs of work. A wall is reported, not bypassed.
- Headless browser automation. The process stays a single axum binary with no browser dependency.
- Account login. The bot never authenticates as a user and never sends user cookies.

## Design

`ScrapeClient` owns a base `wreq::Client`, the delay, `BlockGuard`, `ExitBudget`, an optional
`ProxyPool`, a client cache keyed by proxy, and a request counter.

`build_client` sets a 30 s timeout, a redirect limit of 10, a default `Accept-Language` header and,
when `SCRAPER_IMPERSONATE` is non-empty, `Emulation::Chrome149`. A fixed `SCRAPER_PROXY` is applied
to that client. `with_base` builds a variant against a local root for tests and mirrors with no
proxy and no emulation.

API calls add the headers the app requires: `authorization` with the shared Android client
credential, `user-agent: okhttp/4.10.0`, `accept: application/json` and the German language header.
Without them the API answers 401. The credential identifies the app, not a user, and is identical
in every install.

`get_with_headers` is the only path to the wire:

1. A paused guard returns `BLOCKED` before any socket work.
2. An empty proxy pool is refreshed before the first attempt.
3. Each attempt sleeps `retry_backoff × attempt` (skipped on the first), then `1 / SCRAPER_RPS`.
4. 2xx consumes one unit of the exit budget and returns the body.
5. 401, 403 and 429 drop the exit, increment the block streak, and continue.
6. 5xx and transport errors continue without touching the streak.
7. Other 4xx fail immediately; a spent ladder returns the last reason as `BadRequest`.

`BlockGuard` pauses all scraping for `SCRAPER_GATEWAY_PAUSE_SECS` after
`SCRAPER_GATEWAY_FAILURES` consecutive blocks and clears the streak on any success. `ExitBudget`
rotates to the next pool entry after `SCRAPER_REQUESTS_PER_EXIT` requests through one exit.

`fetch_search` treats a 200 page without listings and without `srchresult` as a wall: it feeds the
same streak and fails, so a block never reads as an empty result set. `api_json` parses JSON and
reports non-JSON answers as parse errors rather than empty documents. `post_json` is the one
non-ladder call, used for the Algolia autocomplete endpoint with its public index keys.

`ProxyPool` downloads the configured community lists, truncates to 120 candidates, validates each
by fetching a search page through it, keeps the ones that return `srchresult` or `aditem`, and
revalidates after 30 minutes. A proxy that fails a real request is dropped immediately.

## Alternatives

- HTML-only scraping. Rejected: the HTML search page is the first surface to be walled, and the
  API carries fields the markup does not.
- Headless Chrome per request. Rejected: process weight, memory and detection surface grow without
  removing the need for a German egress.
- Retrying blocks harder. Rejected: a block wave answered with more requests extends the block.
- Fixed proxy only, no pool. Kept as the supported path; the pool exists because a fixed German
  proxy is a cost the project does not assume.
- A generic HTTP client without emulation. Rejected: the TLS and header order are part of what the
  site checks, and `wreq` provides them without a browser.

## Cross-cutting concerns

- Politeness is the invariant from `docs/design/bot/README.md`: rate limit, block ladder with
  backoff, gateway pause, proxy support, browser TLS fingerprint, German egress. This document is
  the implementation of that line; no other doc restates it.
- One process, no external services. The pool and the guard are in-memory state; a restart clears
  the block streak and the validated pool.
- Credentials: the app API credential is a constant, not configuration, and no user credential is
  stored or sent. Proxy credentials, when configured, never leave the proxy client.
- Free proxies are untrusted: they can log or modify traffic. Only public listing and search data
  passes through them, and the validation canary is a public search page.
- Configuration is read from the environment; the variable table lives in `README.md` and is not
  duplicated here.
- SeaORM and the migrations are untouched by this subsystem. `AppError::Blocked` is rendered as
  `429 BLOCKED` by the API layer.

## Migration and rollout

The Python reference used `curl_cffi` with the same fingerprint and the same ladder. The Rust port
keeps the policy and moves the crawl to `ads.json`; the HTML search parser stays for the proxy
validation canary, and `site_html` serves similar ads. Rollout is a straight replacement: no
schema change, no data migration, and the default configuration already points at the API.

## Metrics

- `cargo test` passes 179 tests across 36 files; client tests cover URL construction, filter token
  mapping and the ladder helpers. The e2e crawl runs against a mocked upstream, never the site.
- With no proxy from a non-German host: three attempts over roughly 8 s, then
  `{"code":"BLOCKED","message":"crawler paused after repeated blocks"}`; a second crawl answers
  immediately without a request. Free pool on 2026-12-13: 240 candidates, 0 usable.
- `POST /api/crawl` against the real API from a German IP stored 50 of 50 listings, zero errors.
- Target, not measured: a 30-day block rate below 1 % of requests on a fixed German proxy.

## Open questions

- Should the free pool stay enabled by default when its measured yield is zero? It costs a
  validation round of up to 120 outbound requests per refresh.
- The app credential is pinned in source. If it rotates, the client fails with 401 and the ladder
  reports a block; a startup probe could tell the two apart.
- Redirects are capped at 10 but not inspected. A redirect to a challenge host is followed and
  then classified by status.
