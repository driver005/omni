# Design Doc 0006 — REST API, web UI, scheduler and operations

Author: Adrian Fernandez
Created: 2026-12-14
Status: Accepted
Reviewers: —

## Objective

Define the process surface and the operating loop: one axum router serving the JSON API, the
seven-page htmx suite, the 19 upstream routes at two mounts and five embedded assets, plus the
background task that crawls and notifies, the error envelope, caps, health payload and
configuration layering.

## Background

`app::run` is the lifecycle: read the environment, create `data/`, open SQLite, build scraper and
analyst, assemble `AppState`, spawn the scheduler, merge the routers, serve until `ctrl_c`. Endpoint
list and environment table live in the README, not here.

## Goals

- One router assembly: `api::router(state).merge(web::router(state))` over one `AppState`.
- A stable error envelope for application routes, with the upstream envelope untouched.
- Pages that render from SQLite only, with no external assets and no runtime build step.
- A Tailwind v4 stylesheet compiled once by the pinned standalone CLI, committed and embedded.
- An editorial visual system: warm paper, serif display, green accent, state-only colour, tabular
  numerals, light and dark themes, compact density.
- A bounded, stated scheduler cadence and delivery that survives a restart.

## Non-goals

- Authentication, accounts, per-user isolation, TLS termination.
- WebSocket or SSE updates; the dashboard polls.
- A durable job queue, a cron library or exactly-once delivery.
- A `/metrics` endpoint, a tracing exporter, horizontal scale.
- A Node build chain at runtime. The CSS build is a development script; `cargo run` never invokes it.

## Design

| Group | Declarations | Source |
|---|---|---|
| Application JSON | 35 routes, 37 method-path pairs (`/api/searches` and `/api/shopify-stores` are GET and POST) | `src/api/mod.rs` |
| Upstream parity | 19 paths × 2 mounts = 38 routes | `src/api/upstream.rs` |
| Web suite | 24 routes, 25 method-path pairs: page shells, htmx partials, form actions, 5 static | `src/web/mod.rs` |

97 declarations and 100 method-path pairs (the 35 application routes include the three health
paths); the upstream router is applied last, so `/api/*` is never shadowed. `AppState` holds
database, configuration, scraper, analyst and upstream client. Dashboard, products, listings,
searches, notifications, settings and health read SQLite; the browser's own filters run SQL over
the local database; suggestions, sellers, stores, categories, locations, batch, views, similar and
the verticals fetch through the scraper (0003) and cache (0007).

### Errors and caps

`AppError` maps `NotFound` to 404, `BadRequest` and `Parse` to 400, everything else to 500, body
`{"error": "<message>"}`; parity routes keep their own four-case envelope with the `errors` map.

Caps: `limit` 1..=200 (default 50), batch 20 ids, views 50, `max_pages` 1..=10, suggestions 20,
location limit 50, search interval minimum 60 seconds, default 3600. Blank fields are a 400 before
work; `DELETE /api/searches/{id}` sets `enabled = 0` and answers 404 if unknown.

### Web suite

Seven maud pages share `layout::shell`: Übersicht (`/`), Produkte (`/products`), Produktdetail
(`/products/{id}`), Anzeigen (`/listings`), Suchen (`/searches`) with a source select, Benachrichtigungen
(`/notifications`), Einstellungen (`/settings`) with Amazon/eBay status and Shopify shop
management. The shell renders the top bar, active navigation,
skip link, crawl dialog and toast region; `components` holds rating badges, KPI blocks, empty
states, thumbnails, status dots and an inline SVG sparkline.

Interaction stays htmx-first: filter forms on Produkte and Anzeigen `hx-get` into a partial,
pagination links swap `#listing-results` and push the full URL, search toggle and immediate crawl
post to form actions, notification read actions refresh the inbox, and the top-bar crawl dialog
posts to `POST /crawl` and answers a toast. Every form also works as a plain HTTP request.

Styling is Tailwind v4. `static/input.css` imports Tailwind with `source(none)`, points `@source`
at `src/**/*.rs` and defines semantic CSS variables (`--c-paper`, `--c-ink`, `--c-brand`, …) that
`.dark` remaps; `@theme inline` exposes them as utilities so `bg-paper text-ink border-line`
switch with the theme. `scripts/build-css.sh` downloads the pinned standalone CLI to `tools/`
and writes minified `static/app.css`, which is committed and embedded. An inline boot script sets
`.dark` from `localStorage` or `prefers-color-scheme` before paint; `static/app.js` handles the
theme toggle, crawl dialog and toast lifetime. Display type is a serif stack (Iowan/Palatino/
Georgia) with a system sans body; no webfont is fetched.

The product chart reads `/api/products/{id}/history`, draws with uPlot using the CSS variables for
stroke and grid, adds a dashed median series, and filters client-side by 30 days, 90 days or all;
the legend stays hidden and the x-axis formats German day/month ticks. A `ResizeObserver` keeps the
chart at the host width.

### Scheduler

One task spawned at boot, looping on a 30-second sleep. Each tick selects up to 5 due searches
(`enabled = 1`, never run or older than `interval_seconds`), runs each with `max_pages = 1`, then
flushes up to 20 notifications. Due-ness comes from `crawl_runs`; failures log and the pass continues.

### Notifications

The crawl path writes `new_listing` and `price_drop` rows with a readable body (`Preis · Ort`, or
`alt → neu · Ort` for drops). The inbox marks rows read through `notifications.read_at`
(migration `0002`), separate from delivery `sent_at`. The dispatcher is a no-op unless
`NTFY_URL` is set or both Telegram values are; with no channel, `flush` returns 0 and rows stay
pending (tested). Each pass sends the 20 oldest unsent rows to every configured channel: ntfy as a
POST with the title in a `Title` header, Telegram as `sendMessage` with `chat_id` and the title. Only
when both succeed is `sent_at` set; a failed channel leaves the row pending, so ntfy success plus
Telegram failure resends ntfy next pass. Delivery is at-least-once; duplicates are accepted.

### Health and configuration

`/api/health` runs `count(*) FROM listings` and reports status, count, AI provider and whether a
static proxy is set; a storage failure becomes 500. `/health` and `/kleinanzeigen/health` answer
`{"status": "ok", "endpoints": [..19 paths..]}` with no database access and no scrape.

`Config::from_env` runs once: empty strings count as unset, flags accept `1/true/yes/on`, numbers
parse as `f64` and truncate, and a malformed number makes `main` exit 1. Accessors guard the rest
(`max_retries.max(1)`, a zero rate becomes 1/s); variables are in the README and nothing reloads.

## Alternatives

- Separate frontend build, or assets from disk. Rejected: both break the single-binary rule.
- SeaORM entities as the JSON contract. Rejected: explicit rows keep JSON stable across schema
  changes, and parity objects are not entities.
- A cron crate or external scheduler. Rejected: a loop plus a due query is restart-safe, and inline
  notifications would let one webhook failure fail an ingest.

## Cross-cutting concerns

- One process: axum server, SQLite through SeaORM, background scheduler, no external services.
- No `sqlx`; migrations are the source of truth, and this surface adds none.
- REST plus htmx only; htmx and uPlot are embedded and no external asset is served.
- Scraping is polite (0003); every scrape-backed read shares the crawler's client and limits.
- AI is local only, with heuristic fallback (0005); a model outage changes neither routes nor loops.
- The 19 upstream endpoints answer at their root path and under `/kleinanzeigen`.
- `jobs/` is the only writer of products and prices; money is `i64` cents, UI German, logs English.

## Migration and rollout

The surface is additive: both routers share one state and database, and parity routes were mounted
after the application routes. The suite adds migration `0002_notification_read.sql`
(`notifications.read_at` plus a created-at index) and no data backfill. The Tailwind stylesheet is
rebuilt by `scripts/build-css.sh` whenever a template class changes and is committed with the
template that needs it. Tests call the router with `oneshot` over a temporary SQLite file.

## Metrics

- 97 route declarations, 100 method-path pairs: 35 application (3 health), 38 parity, 24 web.
- 208 test functions under `src/` and `tests/`; `tests/routes.rs` covers every suite page, the
  partials, search creation/toggle and notification read; `tests/sources_flow.rs` covers
  multi-source pages, store forms and connector APIs; `src/web/listings.rs` covers the euro
  parser.
- Embedded assets total 132,533 B (Tailwind 27 KB, htmx, uPlot, app.js); tick 30 s, ≤5 searches
  and 20 notifications.
- Targets, not current: p95 pass duration, delivery success per channel, dashboard time to first byte.

## Open questions

- `CRAWL_INTERVAL_SECONDS` (default 900) is parsed but unread; wire it into `POST /api/searches` or
  drop the key. New searches default to 3600.
- Static responses carry no cache headers, so each page load refetches ~100 KB.
- No auth, no TLS; `BIND=0.0.0.0:8080` would expose crawl triggers and search creation.
- A partial channel failure duplicates a notification; record per-channel delivery or accept it.
- The scheduler is not cancelled on shutdown, has no instance guard, and exposes no counters; its
  only output is tracing logs.
