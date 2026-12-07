# 0010 — Rust-native durable execution

Status: in progress. The first slice is `crates/durable` (append-only history plus deterministic
replay) with migration `0208_execution_events.sql`.

## Objective

Give the orchestrator Temporal's durability properties — event-sourced history, deterministic
replay, activity task queues, timers — without a Go runtime, a second database, or a non-permissive
license.

## Background

Two off-the-shelf engines were evaluated and rejected as forks:

| Option | Size | License | Verdict |
| --- | --- | --- | --- |
| Restate server | 51 crates, 560,115 LOC Rust | BUSL-1.1 | source-available, production restrictions |
| Temporal server | 3,416 Go files, 1,212,839 LOC | MIT | would put a Go platform in a Rust product |
| `temporalio-sdk` | client only | MIT | requires the Go server to execute workflows |

A shallow Temporal checkout is kept at `third_party/temporal` (git-ignored, fetched by
`scripts/fetch-temporal.sh`) purely as the architecture reference. Nothing from it is linked in.

## Mapping

| Temporal | This repository |
| --- | --- |
| `service/frontend` (gRPC API) | `app/crates/api` REST surface plus the task endpoints |
| `service/history` (sharded event-sourced state) | `crates/durable`: `execution_events` + `HistoryStore` + `Replay`; one row lock per execution instead of shards |
| `service/matching` (task queues, leases) | `task_instances` with leases and `FOR UPDATE SKIP LOCKED` claims |
| `service/worker` (system workflows) | the worker binaries: routing, connectors, webhook relay |
| persistence drivers (Cassandra/Postgres/MySQL) | PostgreSQL through SeaORM |
| visibility store (Elasticsearch/SQL) | `analytics_daily_rollups` plus SQL over history |
| archival | the outbox and webhook deliveries |
| workflow timers | `TIMER_STARTED` / `TIMER_FIRED` events plus a poller |
| shard ownership | `SELECT ... FOR UPDATE` on the execution row |

Deliberate divergences: no sharding, no multi-cluster replication, no archival to blob storage,
PostgreSQL only, and REST instead of gRPC.

## Phases

1. **History and replay** — append-only `execution_events`, `ExecutionEvent`, `HistoryStore`,
   `Replay::fold` rejecting gaps, duplicates, and events after terminal. In progress.
2. **History-backed engine** — `Engine::start_workflow` writes `EXECUTION_STARTED` and the first
   `TASK_SCHEDULED`; `on_task_terminal` appends completion or failure; a restarted engine rebuilds
   state from history instead of trusting in-memory maps.
3. **Timers** — `TIMER_STARTED`/`TIMER_FIRED` replace the current `timeout_ms` scans; a poller
   appends the fired event when the deadline passes.
4. **Single writer** — a per-execution advisory lock so two engines cannot append concurrently.
5. **Visibility** — derive execution search fields from history, feeding the existing analytics
   replica instead of scanning domain tables.
6. **Retirement** — once history replay covers execution state, delete the duplicated state in
   `workflow_executions` that the engine currently keeps in step by hand.

## Blindness rules

1. Event payloads carry identifiers, statuses and counts only. Ciphertext stays in
   `task_instances` and `payment_intents`, never in `execution_events`.
2. The history store never parses a payload for routing and never logs one.
3. Replay is pure: given the same events it produces the same state, and it is the only reader of
   event payloads.

## Cross-cutting concerns

1. **Recovery** — an engine restart replays from sequence 1; the append path rejects a duplicate
   sequence so two writers cannot silently diverge.
2. **Ordering** — `(execution_id, sequence)` is unique; readers always see a contiguous prefix.
3. **Cost** — one insert per state transition, indexed by execution, same order of magnitude as the
   task updates the engine already performs.

## Open questions

1. Whether timers belong to history or to a separate `execution_timers` table with a due index.
2. Whether history compaction is needed once executions finish; Temporal keeps full history, which
   is simple but grows without bound in one table.
