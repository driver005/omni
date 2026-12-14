# Design Doc 0007 — Upstream API parity

Author: Adrian Fernandez
Created: 2026-12-14
Status: Accepted
Reviewers: —

## Objective

Serve the 19 endpoints of [omkarcloud/kleinanzeigen-scraper](https://github.com/omkarcloud/kleinanzeigen-scraper)
(MIT) at their path and at `/kleinanzeigen<path>`, with the same parameters, response key sets,
pagination, error envelopes and status codes. The Python repository is the contract;
`tests/fixtures/upstream/*.json` are real responses from the source it reads.

## Background

The reference is the compatibility target because it is the only documented consumer of the app
JSON API, and its fixtures are captured from production. Two things made a straight port
impossible: the reference reads the API, not the site HTML, and it decorates every payload with a
JAXB wrapper that has to be flattened before it matches the documented key sets. The suite therefore
runs against saved payloads, and a live smoke run against a German egress checks the wire.

## Goals

- All 19 endpoints, at both mounts, with the reference parameter names and defaults.
- Identical JSON for every documented object, including key order-independent key sets.
- Identical validation: every failing field in one 400, same message text, same status codes.
- Pagination links that are absolute, ordered and re-encoded exactly once.
- No network in the test suite.

## Non-goals

- Byte-for-byte header or TLS parity with Python. Transport is shared with the crawler and
  documented in 0003.
- Re-implementing marshmallow internals. The schema tables are ported, the framework is not.
- Keeping upstream response quirks that only exist to serve its own examples.

## Design

### Transport

The reference does not scrape HTML for data. It calls the app JSON API:

```
https://api.kleinanzeigen.de/api
  ads.json                                    search
  ads/<id>.json                               one listing
  v2/counters/ads/vip?adIds=                  view counts
  users/public/<id>/profile                   seller
  stores/<id>.json, stores.json?urlExtension= stores
  categories.json                             category tree
  attributes/metadata/<category id>.json      filters
  locations.json?q=|?latitude=&longitude=     locations
  locations/<id>.json?depth=1
  locations/top-locations.json
  suggestions.json                            search box
```

Similar ads are the only HTML-derived block (`article.aditem` under "Das könnte dich auch
interessieren").

### Response objects

| Object | Keys |
| --- | --- |
| Listing | id, title, link, description, type, status, is_buy_now, accepts_offers, has_secure_payment, is_top_ad, views, image_count, price, category, location, shipping, seller, attributes, images, virtual_tours, documents, promotions, legal_notice, posted_at, updated_at |
| Price | amount, currency, type, is_negotiable, is_free, original_amount, is_reduced |
| Category | id, name, slug, parent_id (+ path on cards) |
| Listing location | id, name, postal_code, locality, state, street, latitude, longitude |
| Shipping | is_available, carriers |
| Seller (listing) | id, name, link, type, account_type, member_since, phone, logo, rating, store |
| Rating | score, satisfaction, friendliness, reliability, reply_rate_percent, reply_time |
| Attribute | key, name, value, raw_value, unit |
| Image | link, thumbnail_link |
| Seller profile | id, name, link, type, account_type, member_since, has_secure_payment, active_listings, total_listings, followers, rating, store |
| Store profile | id, name, slug, link, seller_id, summary, description, highlights, website, phones, account_type, is_active, is_commercial, has_showcase, logo, header_image, images, address, opening_hours, legal_notice (+ seller) |
| Filter | key, name, type, is_searchable, is_range, is_multi_select, unit, min, max, group, depends_on, child_filter, options, suggested_values |
| Location | id, name, link, postal_code, state, latitude, longitude, radius_km, parent_id, children_count, children |

`children` is omitted for location search, nearest and top; present one level deep on details.

### Pagination

Six listing lists lift the block to the top level: `count, per_page, current_page, total_pages,
next, previous`. `count` is the upstream total, `total_pages` is `ceil(min(count, 10000) / page_size)`,
and `next`/`previous` are absolute links built from the raw query with `page` replaced and every
other parameter preserved in the caller's order, re-encoded with `+` for spaces.

### Caching

Every API answer is memoised in-process with the reference TTLs, so a list of results does not
refetch the same tree per item and repeated searches stay off the wire:

| Data | TTL |
| --- | --- |
| Search | 10 min |
| Suggestions | 1 day |
| Inventory, listing | 30 min |
| Similar | 2 h |
| Views | 10 min |
| Seller | 6 h |
| Store | 12 h |
| Categories | 7 d |
| Filters | 3 d |
| Locations | 30 d |

Empty search pages, empty view counts and block pages are not cached, so a query that starts
returning results shows them immediately.

### Parameters

- `page` 1..=10000, `page_size` 1..=100, `page * page_size <= 10000`, default 25.
- `radius` 0..=500, `latitude` -90..90, `longitude` -180..180, latitude and longitude together.
- `min_price`/`max_price` accept `12,50`; `free_only` overrides both to 0.
- Flags accept `true/1/yes/on` and `false/0/no/off`.
- `sort`: newest, price_asc, price_desc, distance (inventory has no distance); `seller_type`:
  private, commercial; `ad_type`: offer, wanted.
- `listing`, `seller`, `store`, `category`, `location`, `query` accept ids, links or names as the
  reference resolves them; `listings` accepts comma-separated ids or links (20 batch / 50 views).
- `filters` uses `key:value` pairs, ranges `low-high` become `"low,high"`, `_s`/`_i` suffixes are
  stripped.
- Unknown parameters are rejected.

Validation collects every failing field in one response: the `errors` object lists each field with
its messages in first-failure order, and `error` joins them with `"; "`. Types, ranges, choices,
refs, flags, cross-field rules (result window on `page`, unpaired coordinates on `latitude`,
location with coordinates on `location`, radius or `distance` sort without a place) and `filters`
syntax all report this way.

Vertical mappings (cars, real estate, jobs) are the tables in `kleinanzeigen/schemas.py`; jobs
answers `field_counts` instead of `category_counts`, cars echo `make`/`model`, real estate echoes
`type`.

### Errors

| Case | Status | Body |
| --- | --- | --- |
| Invalid/unknown params | 400 | `{"error": "Invalid parameters: ...", "errors": {field: [msg]}}` |
| Price order, model without make, unknown category/location/filter option | 400 | `{"error": "<message>"}` |
| Missing listing, seller, store, location id | 404 | `{"error": "<upstream message>"}` |
| Parse, upstream, blocked | 500 | `{"error": "kleinanzeigen <path> failed: <text>"}` |

### Verification

Fixtures from the reference repository are the oracle: `cargo test` must assert exact key sets and
representative values for every normaliser and every handler, without network access.

`tests/fixtures/upstream/live/` adds samples captured from the real API (provenance in
`SOURCES.md`): price reductions, shipping carriers, documents, store profiles, postal locations,
real category cards and the Algolia hit shape. Virtual tours and multi-value attributes did not
occur in the live sample (36 details, ~650 search rows); their fixtures are schema-shaped and
marked as constructed.

## Alternatives

- Scrape the site HTML like earlier versions did. Rejected: the site serves a bot wall to this
  egress, and the API payload is richer and already normalised.
- Re-implement only the endpoints the bot uses. Rejected: the mismatch surfaces as silent shape
  changes for consumers, and the reference is small enough to port whole.
- Vendor the Python server behind a sidecar. Rejected: the project is a single binary with no
  Python runtime to maintain.

## Cross-cutting concerns

- One process: axum, SQLite through SeaORM, background scheduler. No external services.
- No `sqlx`; hand-written SQL migrations in `migrations/` stay the source of truth.
- REST plus htmx only, with htmx and uPlot embedded in the binary.
- Scraping is polite: rate limit, block ladder, gateway pause, proxy support, browser TLS
  fingerprint, German egress.
- AI is local only and falls back to the deterministic heuristic, so a model outage never stops
  the bot.
- Everything upstream answers goes through the same cached `ApiSource` seam, so tests replace the
  network with fixtures.

## Migration and rollout

The parity layer is additive: the bot's own `/api/*` routes and the upstream routes share one axum
state and one database, and the upstream routes are mounted at both paths in one router. The
contract changed three times during development (crawler moved from HTML to the app API, `Accept
Language` and app credential headers added, pagination lifted to the top level); each change kept
the fixture tests green before the live smoke ran.

## Metrics

- 19 endpoints mounted at two paths, 38 routes.
- 208 tests, including fixture tests for every normaliser and handler and live-captured samples
  under `tests/fixtures/upstream/live/`.
- Live smoke: all 19 endpoints answer 200; `/search` returns ~885k results.
- Cache: repeated categories call 1.16s to 10ms, search 1.06s to 6.7ms on the German host.

## Open questions

- Should the cache live in SQLite so a restart does not refetch the category tree?
- The reference has no documented contract for rate limits; the current ladder is shared with the
  crawler. Split them if upstream consumers start hammering the parity endpoints.
- Virtual tours and multi-value attributes never appeared in the live sample. If a consumer relies
  on them, capture a real payload and drop the schema-shaped fixture.
