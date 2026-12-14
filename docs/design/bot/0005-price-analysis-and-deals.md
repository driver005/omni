# Design Doc 0005 — Price analysis, deal scoring and local AI

Author: Adrian Fernandez
Created: 2026-12-14
Status: Accepted
Reviewers: —

## Objective

Turn one listing into a canonical product and a price verdict inside the process: one
`PriceAnalyst` trait, three interchangeable backends, one JSON contract, and a deterministic
fallback that keeps the crawl running when the model does not answer. Storage is 0002, caller 0004,
surface 0006.

## Background

The pipeline needs two facts it cannot read off the price: what the product is, and whether the asking
price is low against the history already collected. The model is optional, local and variable in
quality, and a crawl must not fail because a chat completion timed out. Every backend failure falls
back to the deterministic heuristic.

## Goals

- One trait, `PriceAnalyst`, shared by crawl, email ingest and scheduler.
- Extraction under a JSON-only contract, with prompt and parser reading one schema literal.
- Three backends behind that trait: OpenAI-compatible server, local agent CLI, heuristic.
- Scoring, market range and red flags identical across backends, and degradation on every failure.

## Non-goals

- Remote inference or hosted APIs. AI is local only.
- A model in the scoring path: `deal_score`, `FairPrice` and `DealRating` are arithmetic.
- Comparable selection by product similarity; `estimate` ignores the item it receives.
- Fine-tuning, embeddings, OCR or image input. Only title and description are read.

## Design

`extract` is the only async method and the only one a backend overrides; the other three are
provided, so `analyse` composes them and every provider yields the same `Analysis`.

| Method | Model | Output |
|---|---|---|
| `extract(title, description)` | yes | `ExtractedItem` |
| `analyse(item, description, price, prices)` | no | `Analysis` |
| `estimate`, `summarize`, `red_flags` | no | range, German sentence, flags |

`ExtractedItem` is the JSON contract: `product_name`, `category`, `brand`, `model`, `condition`,
`key_specs`. `EXTRACTION_SCHEMA` is the literal in the prompt and `serde_json` parses the same
struct, so the two cannot drift; the server sends `response_format: json_object` and
`temperature: 0`. Normalisation trims, lowercases `category` (default `unknown`), drops empties and
rejects a blank `product_name`.

### Backends

| Provider | Transport | Failure modes |
|---|---|---|
| `server` | `POST {base_url}/chat/completions`, optional bearer, `AI_TIMEOUT_SECONDS` | client build, timeout, non-2xx, empty envelope, bad JSON |
| `cli` | `AI_CLI` split on whitespace, no shell, prompt on stdin, `kill_on_drop` | spawn, timeout, exit code, no JSON object |
| `heuristic` | none | none; pure function of the text |

The CLI backend scans for the first balanced `{...}` block, ignoring braces inside strings, because
agent CLIs wrap answers in prose. The heuristic cuts the title at `|`, `,` or newline, drops a noise
list (`neu`, `ovp`, `top`, `original`, …) and keeps inner hyphens, so `WH-1000XM4` survives; category
is a keyword table searched title-first, condition maps `defekt`, `wie neu`, `neu`, else `gebraucht`.

### Fallback chain and cache

`AI_PROVIDER` is lowercased. `server` builds the client and a build failure logs and yields the
heuristic, so boot never fails on AI configuration; `cli` always builds; an unknown provider logs and
yields the heuristic. `Analyst::extract` serves a cache hit, else calls the backend, and on error
falls back to `fallback.analyze(...)`, cached like a real result.

The key is SHA-256 over title, a `0x00` separator and description: identical text shares an
extraction, an edited description misses. The bound is 10,000 entries; there is no TTL and no model
or prompt version in the key, so a swap needs a restart.

### Market range and score

`FairPrice::from_prices` drops non-positive prices, sorts, and reports the 25th, 50th and 75th
percentile with linear interpolation; an empty sample yields the zero range and
`is_available() == false`. `DealScore` is `listing_price / median`, neutral `1.0` without a market,
and `DealRating` fixes the thresholds:

| Ratio | Rating | Label |
|---|---|---|
| `<= 0.7` | Great | Sehr guter Preis |
| `<= 0.9` | Fair | Fairer Preis |
| `> 0.9` | High | Zu teuer |

Both boundaries are inclusive and pinned by tests. Red flags come from price and text, never from the
model: a price strictly below 50 % of the 25th percentile, payment and shipping phrases (`PayPal
Freunde`, `Vorkasse`, `kein Versand`), and an empty description. The summary names product, price,
range, median, sample size and label; the product is linked at `0.8` and stored with source `local`
(0004).

## Alternatives

- Hosted model API. Rejected: breaks the local-only invariant and adds a network dependency.
- Let the model decide the verdict. Rejected: scores would vary per run and model.
- Regex extraction only. Rejected: the heuristic stays as a floor, but unusual tokens need a model.
- A TTL on the cache. Deferred: a model swap would not invalidate it.

## Cross-cutting concerns

- One process: axum, SQLite through SeaORM, background scheduler; the local model is the only
  external endpoint.
- No `sqlx`. Analyses go through the SeaORM repository, never ad-hoc SQL.
- REST plus htmx only; the result reaches the browser through the routes in 0006.
- Scraping stays polite (0003). This layer adds no requests to Kleinanzeigen.
- AI is local only, with heuristic fallback on every failure; a model outage never stops the bot.
- Money stays `i64` cents end to end; UI strings are German, logs and errors English.

## Migration and rollout

The default is `heuristic`, so the feature works unconfigured; enabling a model is an environment
change only (`server` with `AI_BASE_URL`/`AI_MODEL`, `cli` with `AI_CLI`). The swap is not hot.

## Metrics

- 51 test functions under `src/ai`, including 9 heuristic, 5 cache and 5 facade fallback cases.
- Threshold tests pin `0.7` and `0.9`; a missing market scores `1.0`. No live-model test exists.
- Targets, not current: fallback rate per 1,000 extractions, cache hit rate, extraction agreement on
  200 hand-labelled listings.

## Open questions

- Should the cache key include model and prompt version instead of relying on a restart?
- Should a rating require a minimum sample size? One observation now calls a price `Zu teuer`.
- `estimate` ignores the item, so mixed categories share quantiles; restrict comparables by category.
- Negative caching hides a recoverable failure until restart, and no check rejects an injected name.
