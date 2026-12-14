# Design Doc 0001 — Architecture, scope and process model

Author: Adrian Fernandez
Created: 2026-12-14
Status: Accepted
Reviewers: —

## Objective

One process serves all three surfaces: the JSON API, the htmx UI and the crawl scheduler. Storage is
one SQLite file, specified in 0002. No second deployable, no external queue, cache or database.

## Background

The bot watches Kleinanzeigen for one user on one host with one German egress. Outbound requests
are the scarce resource: `SCRAPER_RPS` defaults to 1.0, and the proxy budget, gateway pause and
block ladder are process-local state in `ScrapeClient`. The tree is 22,129 lines across 89 Rust
files and 12 top-level modules.

Reads (`api`, `web`, `upstream`) and writes (`jobs`, `scrape`, `ai`) share one pool and two caches:
the `ClientSource` TTL map and the extraction cache in `Analyst`. Two processes would duplicate both.

## Goals

- One binary, `kleinanzeigen`, booting with an empty environment in a fixed order: config, database,
  scraper, analyst, state, scheduler, router.
- Scheduler and HTTP fail independently in both directions.
- One `AppState` cloned into every route and the scheduler, with no lock of its own.

## Non-goals

- Multi-user auth, tenancy, per-user limits. The bind default is loopback.
- Horizontal scale, leader election, or a separate crawl worker and job queue.

## Design

### Boot sequence

1. `main` installs `tracing_subscriber` with filter `info,sqlx=warn`; SeaORM's SQLite driver logs
   through `sqlx`, which the application does not otherwise use.
2. `app::run` reads `Config::from_env`, creates `data/`, calls `db::connect` for pragmas and
   migrations.
3. Builds `ScrapeClient`, `Analyst::from_config` and `AppState::new`, then spawns
   `Scheduler::new(state.clone()).run()` and discards the `JoinHandle`.
4. Merges `api::router(state)` with `web::router(state)`, binds `BIND`, serves with
   `with_graceful_shutdown`. Any fatal error ends the process with exit code 1.

### Module map

| Module | Role | Document |
|---|---|---|
| `config`, `state`, `app`, `error` | Environment, shared state, boot, `AppError` | this doc |
| `db` | Connection, pragmas, migrations, repository | 0002 |
| `scrape`, `upstream` | Transport, parsers, parity normalisation | 0003, 0007 |
| `sources` | Amazon, eBay and Shopify connectors | 0008 |
| `jobs` | Crawl, ingest, notifications, scheduler | 0004, 0006 |
| `ai` | Extraction, product match, fair price, deal score | 0005 |
| `api`, `web` | JSON routes, switchboard, htmx pages | 0006 |

### Shared state

`AppState` holds a `DatabaseConnection`, `Arc<Config>`, `Arc<ScrapeClient>`,
`Arc<dyn PriceAnalyst>` and `Arc<ClientSource>`, and exposes accessors only. Mutation stays inside
the components: proxy state in the scraper, caches in `Analyst` and `ClientSource`.

### Routing

`api::router` mounts 31 own routes, then `upstream::routes` adds the 19 upstream paths at the root
and under `/kleinanzeigen` (38 registrations); `web::router` adds 24 HTML, partial,
form-action and static routes. Both
share one `AppState`; `api::upstream::PATHS` feeds the router and `/health`.

### Scheduler

`Scheduler::run` sleeps 30 seconds, then ticks: select at most 5 enabled searches that are due (no
`crawl_runs` row, or `interval_seconds` elapsed since the latest `started_at`), run each with
`run_keyword_search(..., 1 page)` sequentially, then flush pending notifications. Failures are
logged and the loop continues. Scheduled passes cannot overlap; a manual `POST /api/crawl` can.

### Why one binary

`POST /api/crawl` calls the same `run_keyword_search` as the scheduler, so a second binary would
duplicate that path or add an RPC; SQLite has one writer, and the request budget and gateway pause
live in memory, so a second process would serialise writes and double the request rate.

### Shutdown

ctrl-c stops the listener, drains in-flight requests and closes the pool. The scheduler is not
signalled; it ends with the runtime. An interrupted pass leaves a `crawl_runs` row with `started_at`
and no `finished_at`, delaying that search by one interval.

## Alternatives

1. **Server plus crawler binaries.** Rejected: duplicate pipeline, writer contention, doubled budget.
2. **A cron crate instead of the loop.** Rejected: one interval-driven job needs no task graph.
3. **Redis or a queue between crawl and storage.** Rejected: breaks the no-external-services
   invariant and still needs a worker process.

## Cross-cutting concerns

- One process: axum, SQLite through SeaORM, background scheduler, no external services. REST plus
  htmx only; htmx and uPlot are embedded through `web::static_files`, no external assets. This
  document fixes that shape; 0002 fixes the schema.
- No `sqlx` dependency of its own; SeaORM's `sqlx-sqlite` feature supplies the driver only.
- Scraping is polite: rate limit, block ladder with backoff, gateway pause, proxy support, browser
  TLS fingerprint, German egress (0003). One client serves scheduler, API and parity handlers.
- AI is local only; `Analyst` falls back to `HeuristicAnalyst` on failure, so process health never
  depends on a model being up.
- The 19 upstream endpoints answer at the root and under `/kleinanzeigen` (0007). Errors are
  `AppError` values with a stable `code()`; logs are `tracing` with ids, counts and statuses.

## Migration and rollout

Greenfield, no data migration. Landing order: `db`, `state`, `app`, `scrape`, `jobs`, `api`, `web`,
then parity; each step keeps `cargo test` green. Release builds use `lto = "thin"` and `strip = true`;
rollout is a restart, migrations run at boot before the listener binds.

## Metrics

- 89 Rust files, 12 top-level modules, 22,129 lines; 97 route declarations and 100 method-path
  pairs (35 own JSON, 24 web pages/partials/actions/static, 38 upstream).
- 208 tests enumerated by `cargo test -- --list` on this revision.
- Boot check: empty environment, no proxy; `/api/health` answers 200. Target, not yet measured: one
  50-row search page at 1 rps completes within 60 seconds.

## Open questions

- The tick (30 s), batch (5 searches) and `SCRAPER_RPS` are process-wide constants. Expose them as
  configuration, or derive the tick from the smallest interval?
- A manual crawl and a scheduled pass can fetch the same search. Add an in-flight set or a unique
  `crawl_runs` index per search, or accept duplicate requests?
- Shutdown drops the scheduler without finishing the pass. Keep it, or await a bounded cancellation?
