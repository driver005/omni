# Design Doc 0004 — Crawl, normalisation and ingest pipeline

Author: Adrian Fernandez
Created: 2026-12-14
Status: Accepted
Reviewers: —

## Objective

Turn one API search page into stored listings, products, price points, analyses and notifications.
Every ad is processed on its own so one malformed record cannot stop a crawl, and the same path
serves both a keyword crawl and an email link.

## Background

The crawl reads the app JSON API, not HTML (see 0003 for transport). A page arrives from
`ads.json`; each ad has a detail document at `ads/<id>.json`, which carries views, the full seller
and the description. Both shapes pass through `src/upstream/normalize.rs`, which maps the upstream
field names to the public listing object.

Two entry points exist: `run_keyword_search` for a scheduled or manual search, and
`POST /api/inbound/email` for links from a saved-search mail. Both converge on `store_listing`.

## Goals

- Record every crawl in `crawl_runs` with start, finish, fetched, inserted and updated.
- Walk pages until the configured cap, stopping early on a short page.
- Isolate failures per ad; a failed detail call never aborts the page.
- Upsert listings idempotently and detect price drops against the stored value.
- Group listings into products, append a price point and store one analysis per listing.
- Emit a notification for a new listing and for a price drop.
- Ingest email links through the identical pipeline, capped at 50 URLs per request.

## Non-goals

- A first-party IMAP poller. Inbound email is an HTTP hop; a bridge or provider webhook supplies it.
- Backfill or replay of historical pages. Each run reads the current window only.
- A review queue for low-confidence matches. The AI link is stored at a fixed 0.8 confidence.
- Cross-source deduplication beyond the upstream ad id. The id is the identity.
- Bulk transactions per page. Isolation is per ad by design.

## Design

`run_keyword_search` inserts a run with a UUID v7 id and, for a scheduled search, the owning
`search_id`. It then loops pages from 1 to `max_pages` and calls `api_json("ads.json")` with `q`,
zero-based `page` and `size=50`. `normalize::search_page` returns
the rows, `numFound` and the category histogram; the crawl consumes the rows, and the other two stay
available to the parity handlers. A page shorter than 50 rows ends the walk. The run is closed with
`finished_at` and the counters.

`store_row` is the unit of work:

1. Read the ad id. A row without one is a parse error and counts as a failed ad.
2. Fetch `ads/<id>.json`. On failure, fall back to the search row, which already carries title,
   price, location and seller basics.
3. Map the document with `to_listing_detail` into `ListingDetail`: price in cents from
   `price.amount`, images from `images[].link`, attributes, seller, location, date, views.
4. `repo.upsert_listing` writes the listing, replaces its images, and returns `UpsertOutcome` with
   `inserted`, `price_changed` and `previous_price`.
5. A listing without a price stops here: no product, no analysis, no alert.
6. `analyst.extract` normalises title and description into a product. An empty product name stops
   the pipeline for that ad.
7. `ensure_product` upserts by name, `link` writes `product_listings` at 0.8, `record_price`
   appends the observation.
8. `history` reads the product series, `analyst.analyse` scores the ad against it, and
   `record_analysis` stores the result with source `local`.
9. On insert or price drop, `record_notification` writes a `new_listing` or `price_drop` row.

`ingest_detail` is shared with the external sources (0008): Amazon, eBay and Shopify rows arrive
as `SourceListing`s and enter the same upsert, extraction, product, price, analysis and alert
steps with their `source` key. `store_listing_detail` exposes the same path for tests.
`run_external_search` records a run like `run_keyword_search`; `run_shopify_sync` walks a store
catalog and leaves the sync timestamp to the scheduler.

`store_listing` takes a URL or a bare id, extracts the numeric prefix from the last path segment
and runs `store_row`. `ingest_urls` iterates at most 50 URLs, collecting `"<url>: <error>"` strings
into `CrawlReport::errors` while the rest continue.

`extract_listing_urls` splits free text on whitespace and HTML delimiters, percent-decodes each
token so tracking redirects resolve, keeps only `https://www.kleinanzeigen.de/s-anzeige/…` and
deduplicates. Category links in a mail footer do nothing.

`CrawlReport` is serialised as `fetched`, `details`, `inserted`, `updated`, `price_drops` and
`errors`. The scheduler calls the same function with `max_pages = 1` and logs the counters.

## Alternatives

- Detail-only crawl. Rejected: one extra request per ad is the difference between polite and
  hostile when the search row already carries most fields.
- Storing the raw API document as the source of truth. Rejected: the listing table needs indexed
  columns for the dashboard and price history. The full `ListingDetail` is still stored as one JSON
  column for parity reads.
- One transaction per page. Rejected: a bad row would roll back good rows and the run counters
  would lie.
- A persistent job queue. Rejected: the scheduler and the email handler call the same function.

## Cross-cutting concerns

- One process, as stated in `docs/design/bot/README.md`: the crawl runs inside the axum server
  beside the scheduler, on the same SQLite file. There is no worker service.
- SeaORM only, no `sqlx`. The two `crawl_runs` statements in `src/jobs/crawl.rs` are hand-written
  SQL against `migrations/0001_init.sql`, which stays the source of truth.
- AI stays local and optional: `extract` and `analyse` fall through the analyst facade to the
  heuristic on any backend failure, so a model outage degrades matching quality but does not stop
  the crawl. A listing still reaches storage, price history and notifications.
- Notifications are rows, not deliveries. Delivery belongs to the dispatcher in
  `src/jobs/notify.rs`; the pipeline only records intent.
- Rate limits, the block ladder and the proxy policy are 0003's concern. This pipeline makes one
  search request per page plus one detail request per ad and inherits that policy unchanged.
- Environment variables are documented in `README.md` and not repeated here.

## Migration and rollout

Both tables and the run columns already exist in `0001_init.sql`; no migration accompanies this
work. The reference implementation used the same `ads.json` then `ads/<id>.json` order, so the
rollout is a port rather than a redesign. Existing rows keep their ids, which makes the upsert path
safe on the first run.

The first version inserted runs without `search_id`, while the scheduler's due-check joins on that
column, so a scheduled search looked like it had never run and was picked up every tick. Runs now
record the id when the caller supplies it; `tests/crawl_e2e.rs` asserts the link.

## Metrics

- `tests/crawl_e2e.rs` drives one search page through detail, listing, product, price point,
  analysis and notification, asserting each table is populated and `errors` is empty.
- 179 tests across 36 files pass; parsers run on saved fixtures and never touch the network.
- Live run from a German IP: `POST /api/crawl` stored 50 of 50 listings with zero errors;
  `crawl_runs` records fetched, inserted and updated per run and the scheduler logs them.
- Target, not measured: detail-fetch failure rate below 2 % per run.

## Open questions

- The 50-row page size is a literal in the crawl loop and in the early-stop test, so a change in
  the upstream page size is a code change here.
- `crawl_runs.error` exists but is never written; ad-level errors land only in the response body and
  the log.
- Two crawls for the same keywords can overlap through the API and the scheduler. The upsert keeps
  data correct, but price points may be appended twice for one observation.
