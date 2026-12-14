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

- **Amazon:** `https://{AMAZON_DOMAIN}/s?k=...&page=N` through `ScrapeClient::get`; search cards
  are parsed from `div[data-component-type="s-search-result"][data-asin]`, `h2 span`,
  `.a-price .a-offscreen` and `img.s-image`. A page containing `bm-verify`, `validateCaptcha` or
  under 5 KB is reported as a bot check, never as an empty result.
- **eBay:** with `EBAY_CLIENT_ID` and `EBAY_CLIENT_SECRET`, `post_form` exchanges them for an
  application token and `get_with_headers` calls `buy/browse/v1/item_summary/search` (limit 50,
  `newlyListed`). Without credentials, `www.ebay.de/sch/i.html?_nkw=...` is parsed from
  `li.s-card[data-listingid]`.
- **Shopify:** `https://{domain}/products.json?limit=250&page=N` through `get_with_headers` with
  `accept: application/json`, up to `SHOPIFY_MAX_PAGES`. Each product picks the cheapest
  available variant price (falling back to the cheapest variant), keeps `body_html` as plain
  text, vendor as seller, product type as category, images and published time.

### Persistence

Migration `0003_multi_source.sql` adds `source` to `listings` and `searches` (default
`kleinanzeigen`, existing rows stay valid), indexes `listings(source)`, and creates
`shopify_stores(id, domain UNIQUE, name, enabled, interval_seconds, last_synced_at, created_at)`.
`Repo::upsert_listing_from(detail, source)` writes the source; `Repo::upsert_listing` delegates
with `kleinanzeigen`.

### Ingestion and scheduling

`jobs::crawl::ingest_detail` is shared by Kleinanzeigen, external searches and Shopify syncs.
`run_external_search` records a `crawl_runs` row with the search id and ingests every returned
row; per-listing failures go into `CrawlReport::errors`. `run_shopify_sync` walks the catalog
and updates the store's `last_synced_at` after each attempt even on failure, so a broken store
waits one interval instead of retrying every tick. The scheduler selects due searches (`source`
dispatch) and up to five due Shopify stores per tick. `app::run` seeds `SHOPIFY_STORES` at boot.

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
- Scraping is polite: every external request goes through `ScrapeClient`'s delay, block ladder,
  gateway pause and fingerprinted client; no new network stack.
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

- 192 tests; parser tests cover two Amazon cards, three eBay HTML cards, one Browse API summary
  and two Shopify products; `tests/sources_flow.rs` covers cross-source product grouping and
  store/search APIs.
- Live checks on 2026-12-14: Shopify sync of `www.ugmonk.com` fetched and stored 179 products in
  2.2 s with zero errors; Amazon returned a bot check on a later request and the error surfaced
  as a clean 400 instead of an empty result.
- Targets: per-source crawl error rate under 5 %, Shopify sync under 30 s per 1000 products.

## Open questions

- Amazon bot checks are common from shared egress. Add a longer per-source cooldown, a proxy
  rotation hint, or an optional third-party data key?
- eBay tokens are requested per search; cache them process-wide until expiry to save a request?
- Shopify stores can have thousands of products; should syncs be diffed by `updated_at` or
  incremental using `/products.json?updated_at_min=`?
- Cross-source variant matching (size, colour) is left to the AI product name; a SKU/GTIN join
  would be stronger when stores publish identifiers.
