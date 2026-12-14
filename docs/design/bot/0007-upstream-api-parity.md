# Upstream API parity

Target: the 19 endpoints of [omkarcloud/kleinanzeigen-scraper](https://github.com/omkarcloud/kleinanzeigen-scraper)
(MIT), served at their path and at `/kleinanzeigen<path>`. The Python repository is the contract;
`tests/fixtures/upstream/*.json` are real responses from the source it reads.

## Transport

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

## Response objects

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

## Pagination

Six listing lists lift the block to the top level: `count, per_page, current_page, total_pages,
next, previous`. `count` is the upstream total, `total_pages` is `ceil(min(count, 10000) / page_size)`,
and `next`/`previous` are absolute links built from the raw query with `page` replaced and every
other parameter preserved in the caller's order, re-encoded with `+` for spaces.

## Caching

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

Empty search pages are not cached, so a query that starts returning results shows them
immediately. Listing and search calls always hit the API: their payload changes with every
posting.

## Parameters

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

## Errors

| Case | Status | Body |
| --- | --- | --- |
| Invalid/unknown params | 400 | `{"error": "Invalid parameters: ...", "errors": {field: [msg]}}` |
| Price order, model without make, unknown category/location/filter option | 400 | `{"error": "<message>"}` |
| Missing listing, seller, store, location id | 404 | `{"error": "<upstream message>"}` |
| Parse, upstream, blocked | 500 | `{"error": "kleinanzeigen <path> failed: <text>"}` |

## Verification

Fixtures from the reference repository are the oracle: `cargo test` must assert exact key sets and
representative values for every normaliser and every handler, without network access.

`tests/fixtures/upstream/live/` adds samples captured from the real API (provenance in
`SOURCES.md`): price reductions, shipping carriers, documents, store profiles, postal locations,
real category cards and the Algolia hit shape. Virtual tours and multi-value attributes did not
occur in the live sample (36 details, ~650 search rows); their fixtures are schema-shaped and
marked as constructed.
