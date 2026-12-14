# Kleinanzeigen deal finder

Self-contained Rust bot that watches Kleinanzeigen, groups ads into canonical products with a
local AI, keeps a SQLite price history, and serves an htmx UI from the same process. The server
is the bot: one binary, one database, no external services.

## What it does

1. Crawls saved searches through a rate-limited, proxy-aware client.
2. Reads listing JSON from the app API (price, attributes, images, seller, category).
3. Asks a local model to normalize each ad into a product (`brand + model`, category, condition).
4. Groups ads into products, appends every observed price, and flags new listings and price drops.
5. Serves a dashboard, a per-product price chart (uPlot) and a JSON API over the same SQLite file.

## Requirements

- Rust 1.92+
- A **German egress** for scraping. Without it the API answers 403 or a bot wall; the crawler
  reports the failure instead of pretending to work.
- Optional local AI: any OpenAI-compatible server (Ollama, llama.cpp, LM Studio, vLLM) or a local
  agent CLI.

## Layout

```
src/
  main.rs lib.rs app.rs    boot, router assembly, shutdown
  config.rs state.rs       environment configuration, shared request state
  api/                     application JSON API and the 19 upstream routes
  scrape/                  HTTP client, block ladder, proxy pool, HTML parser
  sources/                 Amazon, eBay and Shopify connectors
  upstream/                app-API normalisation, handlers, response cache
  jobs/                    crawl, email ingest, scheduler, notifications
  ai/                      analyst trait, local backends, deal scoring
  db/                      SeaORM repositories and queries
  web/                     maud dashboard, htmx partials, uPlot chart
migrations/                hand-written SQL, embedded by build.rs
static/                    Tailwind source and compiled CSS, htmx, uPlot, app.js
scripts/build-css.sh       pinned Tailwind standalone build (output committed)
tests/                     fixtures, upstream, crawl, suite and cache tests
docs/design/bot/           design docs (this project)
```

- `upstream/` is the parity layer; `jobs/` is the only writer of products and prices.
- Every database model is a SeaORM entity; migrations stay hand-written SQL and are the source of
  truth.
- htmx and uPlot are embedded in the binary; the app serves no external assets.

## Commands

```sh
cargo run
cargo test
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings

./scripts/build-css.sh    # rebuild static/app.css after changing classes
```

The compiled stylesheet is committed and embedded, so running the bot needs no Node or network.

With a proxy and a local model:

```sh
SCRAPER_PROXY=http://user:pass@german-proxy:3128 \
AI_PROVIDER=server AI_BASE_URL=http://127.0.0.1:11434/v1 AI_MODEL=qwen2.5:7b \
cargo run
# http://127.0.0.1:8080
```

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `BIND` | `127.0.0.1:8080` | HTTP listen address |
| `DATABASE_URL` | `sqlite://data/kleinanzeigen.db?mode=rwc` | SQLite file |
| `SCRAPER_PROXY` | unset | Fixed German proxy; wins over the pool |
| `SCRAPER_FREE_PROXY` | `1` | Use the validated free-proxy pool when no fixed proxy is set |
| `SCRAPER_PROXY_SOURCES` | built-in GitHub lists | Comma-separated proxy list URLs |
| `SCRAPER_RPS` | `1.0` | Requests per second |
| `SCRAPER_MAX_RETRIES` | `3` | Attempts per request before failing |
| `SCRAPER_RETRY_BACKOFF_SECS` | `2` | Backoff base, multiplied by the attempt number |
| `SCRAPER_REQUESTS_PER_EXIT` | `300` | Requests through one proxy before rotating |
| `SCRAPER_GATEWAY_FAILURES` | `3` | Consecutive blocks that pause the crawler |
| `SCRAPER_GATEWAY_PAUSE_SECS` | `300` | Pause length after the block threshold |
| `SCRAPER_IMPERSONATE` | `chrome` | Browser TLS/HTTP profile; empty disables it |
| `SCRAPER_USER_AGENT` | `kleinanzeigen-bot/0.1 ...` | Honest user agent |
| `CRAWL_INTERVAL_SECONDS` | `900` | Default search interval |
| `AI_PROVIDER` | `heuristic` | `server`, `cli` or `heuristic` |
| `AI_BASE_URL` | `http://127.0.0.1:11434/v1` | OpenAI-compatible endpoint |
| `AI_MODEL` | `qwen2.5:7b` | Model name |
| `AI_API_KEY` | unset | Bearer token, when required |
| `AI_CLI` | `opencode run` | Command used when `AI_PROVIDER=cli` |
| `NTFY_URL` | unset | ntfy topic for alerts |
| `TELEGRAM_BOT_TOKEN` / `TELEGRAM_CHAT_ID` | unset | Telegram alerts |
| `EBAY_CLIENT_ID` / `EBAY_CLIENT_SECRET` | unset | eBay developer credentials; enables the Browse API instead of HTML |
| `EBAY_MARKETPLACE_ID` | `EBAY_DE` | eBay marketplace for the Browse API |
| `EBAY_ENV` | `production` | `sandbox` switches the eBay API host |
| `AMAZON_DOMAIN` | `www.amazon.de` | Amazon host for Amazon saved searches |
| `SHOPIFY_STORES` | unset | Comma-separated Shopify domains seeded at boot |
| `SHOPIFY_MAX_PAGES` | `4` | Catalog pages per Shopify sync (250 products each) |

## AI contract

The model must answer with JSON only:

```json
{
  "product_name": "Sony KD-55XF9005",
  "category": "tv",
  "brand": "Sony",
  "model": "KD-55XF9005",
  "condition": "gebraucht",
  "key_specs": { "zoll": "55 Zoll" }
}
```

Every backend failure falls back to the deterministic heuristic, so the app never stops because a
model is down. The heuristic needs no network.

## API

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/health` | Status, listing count, AI provider, proxy flag |
| POST | `/api/crawl` | `{ "keywords": "...", "max_pages": 1, "source": "kleinanzeigen" }` runs a crawl; `source` may be `amazon` or `ebay` |
| GET | `/api/listings/recent?limit=` | Latest listings |
| GET | `/api/listings/{id}` | Stored raw listing JSON |
| GET | `/api/products?limit=` | Products with listing counts |
| GET | `/api/products/{id}/history` | Chart-ready price history |
| GET/POST | `/api/searches` | List or register a periodic search; `source` selects `kleinanzeigen`, `amazon` or `ebay` |
| DELETE | `/api/searches/{id}` | Disable a search |
| GET | `/api/notifications?pending=&limit=` | Alert feed |
| GET | `/api/sources` | Configured marketplace connectors and eBay/Shopify status |
| GET/POST | `/api/shopify-stores` | List or add a Shopify-backed store |
| DELETE | `/api/shopify-stores/{id}` | Remove a Shopify store |
| POST | `/api/shopify-stores/{id}/sync` | Sync a Shopify catalog now |
| POST | `/api/inbound/email` | `{ "subject", "text" }` ingests ad links from a saved-search email |
| GET | `/api/search/suggestions?q=` | Search suggestions |
| GET | `/api/listings/batch?ids=`, `/api/listings/views?ids=` | Batch details, view counts |
| GET | `/api/listings/{id}/similar` | Similar ads |
| GET | `/api/sellers/{id}`, `/api/sellers/{id}/listings` | Seller profile and inventory |
| GET | `/api/stores/{id}`, `/api/stores/{id}/listings` | Store profile and inventory |
| GET | `/api/categories`, `/api/categories/{id}/filters` | Category tree and filters |
| GET | `/api/locations/search`, `/api/locations/{id}`, `/api/locations/nearest`, `/api/locations/top` | Locations |
| GET | `/api/cars/search`, `/api/real-estate/search`, `/api/jobs/search` | Vertical searches |

The same 19 Kleinanzeigen endpoints also answer at their root path and under `/kleinanzeigen`, with
the reference parameters and error shape; the contract is
[0007](docs/design/bot/0007-upstream-api-parity.md).

### More marketplaces

- **Amazon** — saved searches with `source: amazon` read the German search page through the
  Chrome-fingerprinted client and parse result cards; a bot-check page is reported as an error.
- **eBay** — saved searches with `source: ebay` use the official Browse API when
  `EBAY_CLIENT_ID`/`EBAY_CLIENT_SECRET` are set (app token cached in memory with a 60 s buffer,
  refreshed on expiry or 401; `EBAY_ENV=sandbox` switches hosts), otherwise the German search
  HTML with both `s-card` and legacy `s-item` markup. No API keys are required: the HTML fallback
  works through the shared Chrome fingerprint and browser headers (`sec-ch-ua` included).
- **Shopify** — add any Shopify-backed domain (seeded via `SHOPIFY_STORES` or managed in
  Einstellungen / `/api/shopify-stores`). The scheduler syncs `/products.json` on the store's
  interval, stopping on the empty page or the 25,000-offset cap; the cheapest available variant
  price is tracked.

All three sources feed the same listings, products, price history and notifications. Listing ids
are namespaced (`amazon:ASIN`, `ebay:ITEM`, `shopify:DOMAIN:PRODUCT`), and the UI hides neither
the source badge nor the source filter. The design is in
[0008](docs/design/bot/0008-multi-source-marketplaces.md).

### Email ingestion

Kleinanzeigen has no webhook API. A saved search in a real account mails new ads; forward those
mails to `POST /api/inbound/email` with `{ "subject": "...", "text": "..." }` and every ad link in
the body is fetched, analyzed and stored exactly like a crawl result.

## UI

A seven-page suite in the editorial style of the Stitch references: warm paper, serif display,
Kleinanzeigen green, hairline rules, tabular numerals, light and dark themes.

- `/` — Übersicht with KPI strip, best deals, recent price drops and newest listings.
- `/products` — searchable, sortable product index with price sparklines.
- `/products/{id}` — price history chart with 30/90/all ranges, median line, ranked offers.
- `/listings` — filter rail and paginated listing table with thumbnails.
- `/searches` — saved searches, interval, last run, pause/activate and "Jetzt crawlen".
- `/notifications` — inbox with unread filter and read actions.
- `/settings` — crawler, local AI, channels, proxy-pool status and Shopify shop management.

Filters, pagination and row actions run through htmx partials; every form also works without
JavaScript. htmx, uPlot and the compiled Tailwind stylesheet are embedded in the binary; no
external asset is served and there is no runtime build step.

## Design docs

- [0001 — Architecture, scope and process model](docs/design/bot/0001-architecture-and-scope.md)
- [0002 — Storage and data model](docs/design/bot/0002-storage-and-data-model.md)
- [0003 — Scraping transport, rate limit and anti-block](docs/design/bot/0003-scraping-transport-and-anti-block.md)
- [0004 — Crawl and ingest pipeline](docs/design/bot/0004-crawl-and-ingest-pipeline.md)
- [0005 — Price analysis and deals](docs/design/bot/0005-price-analysis-and-deals.md)
- [0006 — REST API, web UI and operations](docs/design/bot/0006-api-web-ui-and-operations.md)
- [0007 — Upstream API parity](docs/design/bot/0007-upstream-api-parity.md)
- [0008 — Multi-source marketplaces and Shopify shops](docs/design/bot/0008-multi-source-marketplaces.md)

Each subsystem doc follows the archive template: Objective, Background, Goals, Non-goals, Design,
Alternatives, Cross-cutting concerns, Migration and rollout, Metrics, Open questions.

## Tests

```sh
cargo test
```

Parsers run against saved API and HTML fixtures, so the suite never touches the network. The
repository tests use a temporary SQLite file per test.

`tests/crawl_e2e.rs` runs the whole pipeline against a local mock upstream: search page -> detail
page -> listing, product, price point, analysis and notification. No external site is contacted.

`tests/routes.rs` renders every suite page, exercises the product and listing partials and posts
the search and notification actions against a temporary SQLite file. `tests/sources_flow.rs`
covers cross-source product grouping, the Shopify store API/forms and Amazon/eBay saved searches;
parser fixtures live in `tests/fixtures/sources/`.

`tests/fixtures/upstream/live/` holds samples captured from the real API (provenance in
`SOURCES.md`) that pin the branches the reference fixtures lack: price reductions, shipping
carriers, documents, store details, postal locations and real category cards. The multi-value
attribute and virtual-tour shapes could not be found live and stay schema-shaped.

## Live behaviour (German IP)

Verified against the real API: all 19 upstream endpoints answer 200, `/search` returned ~885k
results, `/listings/details` returned the full 25-key object, `/search/suggestions` uses the
Algolia autocomplete index, and `POST /api/crawl` stored 50 of 50 listings with zero errors.

Upstream answers are cached in-process with the reference TTLs (search 10 min, listing 30 min,
categories 7 d, locations 30 d), so repeated calls skip the wire; empty search pages are not
cached.

## Limits

Scraping is polite by design: one request per second, a retry ladder with backoff, a five-minute
pause after three consecutive blocks, rotation after 300 requests per exit, a Chrome 149 TLS/HTTP
fingerprint and `Accept-Language: de-DE`. Details and measurements are in
[0003](docs/design/bot/0003-scraping-transport-and-anti-block.md).

Without a fixed proxy the app validates community proxy lists from GitHub before using them. These
proxies are untrusted: any of them can log or modify traffic, so the bot fetches public pages only
and marks a proxy dead on the first failure. Measured on 2026-12-13: **240 candidates, 0 usable**.
A paid German proxy or a German host is the practical answer.

## Not built yet

- A built-in IMAP poller. Inbound email is already supported through `POST /api/inbound/email`, so
  an IMAP bridge (or any mail provider's inbound webhook) can forward saved-search mails.
- A review queue for low-confidence product matches.
- Notification delivery tests against a local mock channel.

## Legal note

Kleinanzeigen has no public API and automated access is against its terms. Use this for personal
watching at a polite rate, keep the rate limit at or below one request per second, and expect the
markup to change.
