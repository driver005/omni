# 0011 — Temporal feature parity

Status: in progress. The engine is being grown toward Temporal's execution model one feature at a
time; this document is the scoreboard, so "implement Temporal" has a measurable meaning.

Explicit product decision: **no web UI and no SDKs** — neither Temporal's nor generated ones. The
REST surface is the only interface.

Scope rule: parity is measured against **what a payments workflow needs**, not against a
general-purpose workflow platform. Features that only exist to run Temporal as a multi-tenant
SaaS (sharding, multi-cluster replication, archival to blob storage, web UI) are listed as
out of scope with the reason.

## Scoreboard

| Temporal feature | Status | Where |
| --- | --- | --- |
| Event history per execution | implemented | `crates/durable`: `execution_events`, `HistoryStore` |
| Deterministic replay | implemented | `Replay::fold`, rejects gaps, duplicates, post-terminal events |
| Activity task queue with leases | implemented | `task_instances` claim + lease + `SKIP LOCKED` |
| Activity retries with backoff | implemented | task `max_attempts`; `RetryPolicy` for deliveries |
| Event-sourced engine (history is authoritative) | in progress | phase 2: `Engine` writes and resumes from history |
| Timers / durable sleep | partial | event kinds `TIMER_STARTED` / `TIMER_FIRED`; poller not wired |
| Signals | partial | `SIGNAL_RECEIVED` folds into state; no delivery API yet |
| Child workflows | partial | `CHILD_WORKFLOW_STARTED` / `COMPLETED` counters; no spawn API |
| Continue-as-new | partial | `CONTINUE_AS_NEW` folds as a terminal event |
| Workflow task (replay step) | partial | replay is explicit; the engine still reads cached state |
| Queries (read side effects) | planned | REST read endpoints cover the current needs |
| Updates (synchronous writes) | planned | not required yet |
| Heartbeats and activity timeouts | planned | leases cover crashes; no heartbeat call |
| Task queue priorities / fairness | planned | single priority today |
| Sticky execution / worker cache | out of scope | single-process workers, no cache affinity needed |
| Worker versioning | out of scope | one binary per connector, deployed together |
| Namespaces (multi-tenancy) | out of scope | merchants are the tenant boundary |
| Visibility store with search attributes | partial | `analytics_daily_rollups`; no execution search |
| Retention and archival | out of scope | payment records are kept, not expired |
| Multi-cluster replication | out of scope | single cluster by design |
| History sharding | out of scope | one PostgreSQL database; per-execution lock instead |
| gRPC frontend + CLI + web UI | excluded by decision | no UI will be built; REST is the only surface |
| Language SDKs | excluded by decision | no Temporal SDK and no generated client SDKs |

## Phases to close the gap

1. **History-authoritative engine** — `start_workflow` appends `EXECUTION_STARTED` and the first
   `TASK_SCHEDULED`; `on_task_terminal` appends completion or failure; a restarted engine folds
   history instead of trusting in-memory maps. This is the single step that makes the durable
   crate load-bearing.
2. **Timers** — arm `TIMER_STARTED`, poll due timers, append `TIMER_FIRED`, wake the execution.
3. **Signals and children** — an append endpoint plus child spawn that records both events.
4. **Single writer** — a per-execution advisory lock so two engines cannot append concurrently.
5. **Visibility** — derive execution search fields from history for the analytics replica.
6. **Continue-as-new** — start a fresh execution and terminate the old history at the handoff.

## What we will never match

Temporal's value at scale comes from sharded history, replication and a general SDK ecosystem.
Reproducing those is a platform company, not a refactor. The engine here aims to be *durable and
replayable without a distributed database*, which is the property the payments system actually
needs.

## Blindness constraints

1. History payloads carry ids, statuses and counters; ciphertext never enters an event.
2. Replay is the only reader of event payloads, and it never logs them.
3. Signals, timers and child executions follow the same rule: metadata in history, ciphertext in
   the task and domain tables.
