# 0012 — Platform tier: namespaces, retention, sharding, worker versions, sticky, replication

Status: designed, queued behind the sqlx removal. No web UI, no SDKs.

Scope rule: every feature here is implemented against a single PostgreSQL deployment first, with the
replication phase as the only multi-cluster piece. Anything that requires a second control plane to
function is split out into its own phase.

## 1. Namespaces

Temporal isolates task queues, retention and visibility per namespace. Here a namespace groups
executions that share a retention policy and a quota boundary; merchants remain the billing tenant.

```
namespaces (
    name          TEXT PRIMARY KEY,          -- 'default', 'sandbox'
    retention_days INTEGER NOT NULL CHECK (retention_days > 0),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
)
workflow_executions.namespace      TEXT NOT NULL DEFAULT 'default' REFERENCES namespaces(name)
payment_intents.namespace          TEXT NOT NULL DEFAULT 'default' REFERENCES namespaces(name)
```

Rules: the API rejects an unknown namespace; claims filter on the worker's namespace set; a
namespace cannot be deleted while it owns executions.

## 2. Retention

Retention is financial-record sensitive: terminal *executions* expire, payment records do not.

```
retention-worker            periodic purge
```

Per pass: for each namespace, delete terminal `workflow_executions` older than `retention_days`
together with their tasks, edges, joins and `execution_events` (same transaction, cascade where the
FK allows). `payment_intents`, `refunds`, `payouts` are never purged. Runs as its own binary with an
interval, mirroring `analytics-worker`.

## 3. Sharding

Temporal shards history across a fleet. Here sharding is logical ownership of executions inside one
database, so two engines never append to the same history concurrently.

```
execution_shards (
    shard_id     INTEGER PRIMARY KEY,
    owner        TEXT,
    lease_until  TIMESTAMPTZ
)
```

`shard_for(execution_id) = fnv1a(execution_id) % shard_count`. An engine claims a shard with
`UPDATE ... WHERE lease_until IS NULL OR lease_until < now() RETURNING ...`, and additionally takes
`pg_try_advisory_lock(shard_id)` for the process lifetime. `EXECUTION_STARTED` is only appended by
the shard owner; a takeover waits for the previous owner's lease to expire.

## 4. Worker versioning

Connectors deploy one binary per provider; a bad build must not receive new tasks while older tasks
finish.

```
worker_versions (
    worker_id    TEXT PRIMARY KEY,
    build_id     TEXT NOT NULL,
    task_types   TEXT[] NOT NULL,
    status       TEXT NOT NULL DEFAULT 'active'   -- active | draining | retired
)
```

Claims carry `build_id`; the claim query joins active versions and ignores draining ones for new
leases while their in-flight tasks complete. `retired` workers are rejected outright. Version
compatibility is per task type: a connector's task type only accepts its own family.

## 5. Sticky execution

Temporal pins a workflow to a worker so replay is not repeated per task. Our engine interprets a
JSON DAG, so the cache holds `ExecutionState` plus the DAG index.

```
sticky_until TIMESTAMPTZ  -- workflow_executions column
```

A worker that advances an execution keeps its replayed state in-process and writes
`sticky_until = now() + TTL`. While the sticky window is open, claims for that execution are
preferred by the same worker; another worker may steal after expiry and replays from history. The
cache is bounded (LRU, max entries) and dropped on shutdown.

## 6. Replication

The only genuinely multi-cluster feature. A second PostgreSQL cluster receives history events; the
primary keeps serving writes.

```
replication_outbox (
    execution_id UUID,
    sequence     BIGINT,
    kind         TEXT,
    payload      JSONB,
    published_at TIMESTAMPTZ,
    PRIMARY KEY (execution_id, sequence)
)
```

Flow: appending an `ExecutionEvent` also inserts into `replication_outbox` in the same transaction;
a `replication-worker` streams rows to the replica and marks `published_at`; the replica applies
idempotently by `(execution_id, sequence)`. Failover requires the replica to be promoted and the
workers re-pointed, which is an operator runbook, not code. Payloads stay ciphertext or metadata.

## Phases and effort

| Phase | Contents | Estimate |
| --- | --- | --- |
| P1 | namespaces schema + validation + claim filter | half a day |
| P2 | retention-worker + purge transaction | half a day |
| P3 | shard table, ownership lease, advisory lock, history append guard | one day |
| P4 | worker_versions table + claim filter + draining | half a day |
| P5 | sticky cache + `sticky_until` + steal-on-expiry | one day |
| P6 | replication outbox + worker + replica apply | two days |

Each phase is one migration plus one crate or store change, gated by the full test suite and the
payments e2e.

## Deliberate limits

1. Shards are logical, not physical: one database, ownership only. Physical sharding would need
   cross-shard workflows, which payments do not have.
2. Replication is asynchronous and one-way. There is no active-active write path.
3. Retention never deletes financial records; an execution history is operational state.
4. No namespace quotas or rate limits in P1; those need per-namespace counters.
