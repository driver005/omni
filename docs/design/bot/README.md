# Kleinanzeigen bot — design docs

Google-style design documents for the deal-finder bot. One document per subsystem, written or
updated before the code lands. Template: Objective, Background, Goals, Non-goals, Design,
Alternatives, Cross-cutting concerns, Migration and rollout, Metrics, Open questions.

| Doc | Subject | Owner |
|---|---|---|
| 0001 | Architecture, scope and process model | core |
| 0002 | Storage, schema and price history | storage |
| 0003 | Scraping transport, rate limit and anti-block | scraper |
| 0004 | Crawl, normalisation and ingest pipeline | pipeline |
| 0005 | Price analysis, deal scoring and local AI | ai |
| 0006 | REST API, web UI, scheduler and notifications | surface |
| 0007 | Upstream API parity (19 endpoints) | parity |
| 0008 | Multi-source marketplaces and Shopify shops | sources |

Invariants every doc must restate:

- One process: axum server, SQLite through SeaORM, background scheduler. No external services.
- No `sqlx`. SeaORM only, and hand-written SQL migrations in `migrations/` are the source of truth.
- REST plus htmx only. htmx and uPlot are embedded in the binary; no external assets.
- Scraping is polite: rate limit, block ladder with backoff, gateway pause, proxy support, browser
  TLS fingerprint, German egress.
- AI is local only. Every backend failure falls back to the deterministic heuristic, so a model
  outage never stops the bot.
- The 19 upstream endpoints answer at their root path and under `/kleinanzeigen`.
- Every marketplace and shop feeds one ingest pipeline and one canonical product history; listing
  ids are namespaced by source and existing rows default to `kleinanzeigen`.
