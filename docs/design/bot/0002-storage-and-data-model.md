# Design Doc 0002 — Storage and data model

Author: Adrian Fernandez
Created: 2026-12-14
Status: Accepted
Reviewers: —

## Objective

Define the SQLite schema, the migration mechanism and the repository semantics: how a crawl result
becomes a listing, a product link and a price point, and how a price change is detected.
`data/kleinanzeigen.db` is the bot's only durable state.

## Background

The workload is append-mostly: one writer, a few hundred listings per crawl pass, one detail page per
write. Reads are the dashboard, the product page and the JSON API.

`migrations/0001_init.sql` creates 12 tables with 6 indexes in 148 lines;
`0002_notification_read.sql` adds the inbox read marker and its index;
`0003_multi_source.sql` adds `source` to listings and searches, indexes `listings(source)` and
creates `shopify_stores`. A listing keeps its
upstream id, so refresh is an upsert on the primary key, and observations are appended to
`price_points` instead of overwriting a column, which is what makes a drop recoverable and gives
`/products/{id}` its chart.

## Goals

- Schema and indexes as readable SQL in a diff; migrations embedded and drift-checked at boot.
- Idempotent writes that report new and price-changed listings.

## Non-goals

- Down migrations or a rollback path.
- Retention, compaction or archival of listings and price points.
- A second database engine.

## Design

### Conventions

| Concern | Rule |
|---|---|
| Ids | `TEXT`; upstream id for listings, UUID v7 for generated rows |
| Money and time | `INTEGER` cents; ISO-8601 `TEXT` from `Utc::now().to_rfc3339()` |
| Flags and payloads | `INTEGER` 0/1; JSON `TEXT` for `raw_json` (normalised listing, re-parsable) |

### Pragmas

`db::connect` applies `journal_mode = WAL`, `foreign_keys = ON` and `busy_timeout = 5000`; WAL keeps
reads off the writer and the timeout covers a manual crawl during a scheduled pass.

### Migrations

`build.rs` embeds `migrations/*.sql` in filename order as `OUT_DIR/sources.rs`. `db::migrate` creates
`_migrations(version, checksum, applied_at)`, runs a missing version and records it, and aborts boot
on a changed SHA-256. That checksum is the drift defence.

| Table | Purpose |
|---|---|
| `listings`, `listing_images`, `listing_attributes` | One row per ad plus child rows |
| `products`, `product_listings`, `price_points` | Product, match edges, price history |
| `searches`, `crawl_runs`, `notifications` | Schedule, run log, alert queue and read marker |
| `listing_analyses`, `categories`, `settings` | Analysis per listing; reference and config slots (unused) |
| `shopify_stores` | Shopify domains, intervals and last sync |

### Upsert and change detection

`Repo::upsert_listing` reads the stored price and existence, then runs one
`INSERT ... ON CONFLICT (id) DO UPDATE` that refreshes the mutable ad columns, `last_seen`,
`status = 'active'` and `raw_json`; `first_seen`, `url` and coordinates keep their first values.

Children are replaced, not diffed: images and attributes are deleted and re-inserted, image position
being the array index. The return is `UpsertOutcome { inserted, price_changed, previous_price }`,
where `price_changed` is `existed && previous != new` from the read before the write. `jobs::crawl`
records `price_drop` when the price changed and fell, `new_listing` when inserted.

### Product grouping and price history

`ensure_product(name, category, brand)` inserts with `ON CONFLICT (name) DO UPDATE SET updated_at`
and returns the id, so `products_name_idx` is the grouping key: normalised model output, not a
listing field. `link` writes the `(product_id, listing_id)` edge with the AI confidence and
`matched_by = "ai"`, so a listing can move between products when the model answers differently.

`record_price` appends `(product_id, listing_id, price_cents, observed_at)`; `history` reads by
`observed_at`, and `offers` joins active listings to `listing_analyses`, ordered by
`COALESCE(deal_score, 9.99)` then price. A listing without a price stops before the product step.

### Why SeaORM and not sqlx

SeaORM supplies one `DatabaseConnection`, one `DbErr` and typed row decoding, and the API and parity
layers already depend on those types; sqlx would duplicate error mapping and connection handling.
There is no `entity/` module: composite keys (`listing_images`, `product_listings`) and partial
upserts gain nothing from codegen and would add a second description of the schema.

## Alternatives

1. **`sqlx` or `sea-orm-migration`.** Rejected: a second client, or a schema written as Rust builders
   where the SQL diff leaves review.
2. **One JSON document per listing.** Rejected: history and grouping need columns.
3. **A table per product for history.** Rejected: the `(product_id, observed_at)` index is enough.

## Cross-cutting concerns

- One process: axum, SQLite through SeaORM, background scheduler, no external services; connection,
  pragmas and migrations are created once at boot and shared through `AppState`.
- No `sqlx` dependency of its own; `sqlx-sqlite` is SeaORM's driver. Hand-written SQL in
  `migrations/` is the source of truth and there are no generated entities.
- WAL means one writer; the scheduler crawls sequentially. Foreign keys cascade: deleting a listing
  removes images, attributes, analyses and edges and nulls `price_points.listing_id`; deleting a
  product removes its edges and points.
- The file is the backup unit; a copy while running needs a WAL checkpoint, since the `.db` alone can
  miss `-wal` contents.

## Migration and rollout

Forward-only. A change adds `migrations/0004_<name>.sql`, applied in filename order; `0002` added
`notifications.read_at` for the inbox and `0003` added multi-source columns and `shopify_stores`. An applied file
is never edited: the checksum comparison fails boot. Development resets by deleting the file; there
is no down script, and the migrator runs before the listener binds.

## Metrics

- 13 tables, 8 indexes, three migrations totalling 163 lines; 31 `Repo` methods and 2 query helpers.
- 2 repository tests in `src/db/repo.rs`; 192 tests in the suite, including a crawl e2e and a
  cross-source flow test.
- Target, not measured: an upsert stays under 5 ms at 10k listings.

## Open questions

- Scripts run outside a transaction, so a mid-file failure leaves partial DDL and an unrecorded
  version, and the next boot replays into an existing table. Wrap each file?
- `listings.status` is only ever `active`. Add a staleness pass over `last_seen`?
- `price_points` gains one row per observation; aggregate daily after a year, or keep raw? A renamed
  product also splits its history: add an alias table, or a stable product id from the model?
