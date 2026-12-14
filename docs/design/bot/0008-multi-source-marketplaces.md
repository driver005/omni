# Design Doc 0008 — Multi-source marketplaces and Shopify shops

Author: Adrian Fernandez
Created: 2026-12-14
Status: Accepted
Reviewers: —

## Objective

Watch more than Kleinanzeigen: add Amazon and eBay keyword searches and sync any Shopify-backed
store's catalog, with every offer landing in the same `listings`, `products` and `price_points`
tables so one product page compares shops side by side.

## Background

A deal is only a deal relative to other shops. The pipeline already normalises one listing into
an AI-extracted product, a price point and a notification; nothing in that path is specific to
Kleinanzeigen except the fetch step. The three new sources have very different access models:

- Amazon serves a large HTML search page, sometimes with a bot-check interstitial.
- eBay offers an official Browse API (OAuth client credentials) and a search HTML page whose
  current markup uses `s-card` elements.
- Shopify exposes `/products.json` (paged, 250 products per page, no auth) unless the storefront
  adds a bot wall; the shared Chrome TLS fingerprint passed on tested stores.

## Goals

- One `SourceListing` shape for Amazon, eBay and Shopify; ids are namespaced
  (`amazon:<ASIN>`, `ebay:<item>`, `shopify:<domain>:<product>`) so they never collide.
- Saved searches carry a `source`: `kleinanzeigen`, `amazon` or `ebay`.
- Shopify stores are configured in the database (seeded from `SHOPIFY_STORES`), synced on an
  interval by the scheduler or on demand through API and settings.
- External listings enter the same ingest pipeline: upsert, AI extraction, product link, price
  point, analysis, notification.
- The UI and API show the source on listings and offers.

## Non-goals

- Amazon Product Advertising API or signed AWS requests.
- Logging into stores, carts, checkout or price-alert services.
- Matching variants across shops at SKU level; canonical grouping stays with the AI product name.
- Caching external search pages beyond the shared policy; each search crawl is a live fetch.

## Design

### Module layout

`src/sources/mod.rs` defines `SourceListing`, `parse_cents`, `clean_domain`, `html_to_text` and
`detail()` (id prefix, attributes, seller, images). `amazon.rs`, `ebay.rs` and `shopify.rs` each
expose a pure parser (tested against captured fixtures) and an async `search`/`fetch_products`
that uses the shared `ScrapeClient` (rate limit, fingerprint, block ladder).

Price parsing accepts German and decimal formats (`175,00 €`, `EUR 1.299,00`, `199.00`,
`1,299.99`) and returns cents. Amazon links are canonicalised to `/dp/<ASIN>`; eBay item ids come
from `data-listingid` (or `legacyItemId` in the API) and links are `/itm/<id>`; Shopify product
URLs are `/products/<handle>`.

### Transport choices

- **Amazon:** `https://{AMAZON_DOMAIN}/s?k=...&page=N` through `get_with_headers` with
  `browser_headers()`; search cards are parsed from
  `div[data-component-type="s-search-result"][data-asin]`, `h2 span` with title fallbacks,
  `.a-price[data-a-size="xl"] .a-offscreen` with non-strikethrough fallback and `img.s-image`
  (`src` then `data-src`). ASINs are deduped, organic cards replace sponsored duplicates, ratings,
  review counts, brand and the sponsored flag become attributes, and falling prices may be `None`.
  A page containing `bm-verify`, `validateCaptcha`, `captcha`, `Robot Check` or under 5 KB is
  reported as a bot check, never as an empty result.
- **eBay:** with `EBAY_CLIENT_ID` and `EBAY_CLIENT_SECRET`, `post_form` exchanges them for an
  application token that is cached in memory per `(environment, client_id)` until 60 s before
  expiry, with a refresh lock and one retry on 401. `get_api_text` calls the Browse API without
  touching the crawler block ladder, because a bearer 401 is token expiry, not a bot block.
  `EBAY_ENV=sandbox` switches the host. Browse search uses limit 100, `sort=newlyListed`, stops on
  a short page, `total` or the 10,000 offset cap. Without credentials,
  `www.ebay.de/sch/i.html?_nkw=...` is parsed from both current `li.s-card[data-listingid]` and
  legacy `li.s-item` cards.
- **Shopify:** `https://{domain}/products.json?limit=250&page=N` through `get_with_headers` with
  `browser_headers()` and `accept: application/json`, up to `SHOPIFY_MAX_PAGES`. Pages stop on an
  empty `{"products":[]}` (the only reliable end signal), before the 25,000 offset cap (page 100),
  or when the API answers with the 25,000-limit 400; ids are deduped across pages and HTML or
  non-Shopify JSON is a clear parse error. Each product picks the cheapest available variant price
  (falling back to the cheapest variant), keeps `body_html` as plain text, vendor as seller,
  product type as category, images and published time, and adds compare-at, tags, SKU, barcode,
  options and variant labels as attributes.

### Persistence

Migration `0003_multi_source.sql` adds `source` to `listings` and `searches` (default
`kleinanzeigen`, existing rows stay valid), indexes `listings(source)`, and creates
`shopify_stores(id, domain UNIQUE, name, enabled, interval_seconds, last_synced_at, created_at)`.
`Repo::upsert_listing_from(detail, source)` writes the source; `Repo::upsert_listing` delegates
with `kleinanzeigen`.

### Ingestion and scheduling

`jobs::crawl::ingest_detail` is shared by Kleinanzeigen, external searches and Shopify syncs, and
`ingest_source_rows` / `record_result` are the single row loop and counter path. `run_search` is
the one dispatcher used by the scheduler, `/api/crawl` and the web search button: `kleinanzeigen`
goes to `run_keyword_search`, `amazon`/`ebay` to `run_external_search`. Every search and every
Shopify sync writes a `crawl_runs` row through `start_run`/`finish_run` (a failed fetch closes
the run with zero counters instead of leaving it open). `run_shopify_sync` walks the catalog and
updates the store's `last_synced_at` after each attempt even on failure, so a broken store waits
one interval instead of retrying every tick. The scheduler selects due searches (all through
`run_search`) and up to five due Shopify stores per tick. `app::run` seeds `SHOPIFY_STORES` at
boot.

### API and UI

- `POST /api/crawl` accepts `source` (default `kleinanzeigen`); `shopify` is rejected with a hint
  to use the store sync endpoint.
- `POST /api/searches` accepts `source` (`kleinanzeigen`, `amazon`, `ebay`); responses include it.
- `GET /api/sources` reports connectors and eBay mode; `/api/shopify-stores` lists, adds,
  removes and syncs stores.
- `/searches` adds a source select and shows the source on each row; `/listings` filters by
  source and badges non-Kleinanzeigen rows; product offers badge their source; `/settings` gains a
  "Weitere Quellen" panel with eBay/Amazon mode and Shopify store management.

## Alternatives

- Writing separate pipelines per marketplace. Rejected: product grouping, price history and
  alerts would diverge; one ingest function keeps behaviour identical.
- Only official APIs. Rejected: Amazon PA-API needs affiliate approval and AWS signing; eBay API
  is supported but optional so the bot works unconfigured.
- Per-store search queries instead of catalog sync. Rejected: `/products.json` is cheap and gives
  the full catalog, which is what a price watch needs; keyword filtering can happen on offers.
- Treating unavailable Shopify variants as out of stock and skipping them. Rejected: sold-out
  prices still describe the market; availability is stored as an attribute.

## Cross-cutting concerns

- One process: axum, SQLite through SeaORM, background scheduler, no external services.
- No `sqlx`; migration `0003` is hand-written SQL and applied at boot before the listener.
- REST plus htmx only; no external assets; the new UI stays inside the existing shell.
- Scraping is polite: every external request goes through `ScrapeClient`'s delay and fingerprinted
  client, and HTML endpoints use `browser_headers()` (Chrome UA, `sec-ch-ua*`, German
  `Accept-Language`, `Sec-Fetch-*`). Amazon/eBay/Shopify HTML use that shared header set;
  bearer API calls use `get_api_text`, which bypasses the block ladder so a 401 never pauses the
  crawler.
- AI is local only; external rows run the same extract/analyse path and fall back to the
  heuristic.
- Existing Kleinanzeigen listings and the 19 upstream endpoints are unchanged; `source` defaults
  keep old rows and payloads valid.
- The app credential for the Kleinanzeigen API stays untouched; eBay credentials are optional
  environment secrets and are only sent to eBay's token endpoint.

## Migration and rollout

`0003_multi_source.sql` is additive: two `ALTER TABLE ... ADD COLUMN` defaults, one index, one
new table. Existing rows read as `kleinanzeigen`. Saved searches without a source default to
`kleinanzeigen`. Rollout order: deploy migration, then configure `EBAY_*`, `SHOPIFY_STORES` or
add shops in settings, then create Amazon/eBay saved searches or trigger a store sync.

## Metrics

- 208 tests; parser tests cover live Amazon/eBay/Shopify payloads plus edge fixtures (sponsored
  duplicates, missing prices, legacy eBay markup, Browse summaries, Shopify compare-at/options,
  empty page, 25,000 cap, HTML wall, token cache/401 retry); `tests/sources_flow.rs` covers
  cross-source product grouping and store/search APIs.
- Live checks on 2026-12-14: Shopify sync of `www.ugmonk.com` fetched and stored 179 products in
  2.2 s with zero errors; eBay HTML fallback (no API keys) fetched and stored 60 listings with
  zero errors once `browser_headers()` sent the Chrome UA and `sec-ch-ua` headers; Amazon
  returned a bot check on a later request and the error surfaced as a clean 400 instead of an
  empty result.
- Targets: per-source crawl error rate under 5 %, Shopify sync under 30 s per 1000 products.

## Open questions

- Amazon bot checks are common from shared egress. Add a longer per-source cooldown, a proxy
  rotation hint, or an optional third-party data key?
- eBay tokens are requested per search; cache them process-wide until expiry to save a request?
- Shopify stores can have thousands of products; should syncs be diffed by `updated_at` or
  incremental using `/products.json?updated_at_min=`?
- Cross-source variant matching (size, colour) is left to the AI product name; a SKU/GTIN join
  would be stronger when stores publish identifiers.
