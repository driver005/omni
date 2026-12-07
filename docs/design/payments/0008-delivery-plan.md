# 0008 — Delivery plan

Status: in progress. The schema, generated entities, routing engine, routing worker, Stripe
and Square connectors, and outbox store exist. Core payment handlers exist; cancel, sync,
result projection, and the merchant dispatcher do not. Dates are estimates in engineering
weeks, not commitments.

## Objective

Ship the payment switch in parallel workstreams with hard acceptance gates. No workstream
merges into `main` without its gate. The blindness gate is a release blocker, not a warning.

## Background

The platform already has SQL-driven generation, sealed transport, a DAG orchestrator, a
signed result path, and an outbox. The payment work is additive but touches every layer:
schema, generated models, routing, connector processes, lifecycle API, and webhooks.

The main delivery risk is not writing a connector. It is letting plaintext or server-side
routing slip in while the surface grows. The gates are ordered to catch that early.

## Goals

1. Seven workstreams that can run concurrently after the schema contract lands.
2. A gate per workstream with a command, an artifact, and an owner.
3. A blindness test that proves no plaintext reaches the control DB or server logs.
4. A drift gate that proves every model comes from SQL.
5. A fallback end-to-end test that proves the server does not route.
6. A per-connector sandbox suite that proves each matrix row.

## Non-goals

- A fixed launch date.
- Hiring or team assignment. Owners are role names.
- Live traffic before PCI and compliance review.
- A merchant dashboard.
- Connector certification with every provider in phase 1.

## Design

### Workstreams

| ID | Workstream | Scope | Estimate | Status | Depends on |
|---|---|---|---|---|---|
| A | Docs | This directory, glossary, decisions | 1 week | in progress | - |
| B | Schema and generator | Payment migrations, `generator-entities`, drift gate | 2-3 weeks | schema + generator done, gate planned | A |
| C | Routing worker | Rules, envelope, signed branch, fallback | 3-4 weeks | engine + worker done, fallback partial | B |
| D | Connector SDK and workers | Stripe and Square done, Adyen/PayPal SDK, Checkout/Braintree stubs | 6-8 weeks | in progress | B |
| E | Lifecycle and API | State machines, custom actions, idempotency | 4-5 weeks | core handlers implemented; cancel/sync/projection planned | B |
| F | Outbox and webhooks | SQL store, dispatcher, signatures, replay | 2-3 weeks | store + dispatcher + signer done, relay planned | B, E |
| G | Verification and hardening | Blindness, fallback, load, failure injection | 2 weeks, ongoing | planned | C, D, E, F |

### A. Docs

Deliverables:

- `docs/design/payments/README.md` and documents 0001-0008.
- Glossary mapping in the README.
- Decisions recorded in the open-questions sections.

Gate A: docs merged, links valid, no claim of unimplemented code.

### B. Schema and generator

Deliverables:

- Payment migrations in `crates/migrations/sql/0100_merchants.sql` through
  `0200_payment_api.sql`: merchant accounts, payment intents, payment attempts, payment
  methods, customers, mandates, refunds, disputes, payouts, routing, connectors, webhooks,
  idempotency keys.
- `crates/generators/src/entities/` and `EntityGenerator` (done).
- Generated `crates/entities/src/generated/{mod.rs,entities/*.rs}` (done, including
  `ALTER TABLE` columns).
- `Ciphertext` support type in `crates/entities/src/ciphertext.rs` (planned).
- Resource alias for `payment_intents` -> `/v1/payments` (planned).
- Drift gate in `scripts/rust-ci.sh` and CI (planned).

Gate B:

```
cargo test -p schema -p generators -p entities
cargo xtask generate
git diff --exit-code
```

Evidence: generated files compile, every file carries `@generated`, no encrypted column
appears as a query parameter, and the schema scan finds no plaintext payload column.

### C. Routing worker

Deliverables:

- `app/crates/routing-engine` with rule evaluation and weighted splits (done).
- `app/routing-worker` with `route.decide`, prekey publish, and decision log (done).
- `crates/contracts` `ConnectorEnvelope` and signed `ControlToken` branch (done).
- DAG fallback chain and token binding (planned).
- Health input from `connector_health` (planned).

Gate C:

```
bash tests/payments/routing_fallback.sh
```

The test creates a three-branch DAG, fails branch 0 with a retryable code, succeeds on
branch 1, asserts exactly two attempts, asserts a tampered token is rejected, and asserts an
expired token cannot start an attempt. Routing worker down must fail closed. The test does not
exist yet.

### D. Connector SDK and workers

Deliverables:

- A thin shared crate, `app/connector/sdk`, with HTTP, error mapping, manifest types, and the
  Stripe client (done).
- `app/connector/adyen`, `app/connector/paypal`, `app/connector/square` provider
  clients (done or in progress).
- `plugins/connector/stripe` and `plugins/connector/square` workers (done).
- `plugins/connector/adyen`, `plugins/connector/paypal`, `plugins/connector/checkout`,
  `plugins/connector/braintree` workers (stubs).
- Manifest publish, heartbeat, replay cache, timeout lookup (planned).
- Sandbox suites under `tests/payments/connectors/` (planned).
- `tests/payments_e2e.sh` covers routing + Stripe + a mock provider (exists).

Gate D, per connector:

```
bash tests/payments/connectors/stripe.sh
bash tests/payments/connectors/adyen.sh
bash tests/payments/connectors/checkout.sh
```

Each suite covers authorize, capture, void, refund, partial capture where supported, 3DS
where supported, webhook verification, duplicate task delivery, and provider timeout lookup.
A connector with no sandbox credentials may merge with fixtures, but its matrix row stays
`in progress`.

### E. Lifecycle and API

Deliverables:

- State machines in `app/crates/payments` (done, status vocabulary divergence).
- Core handlers in `app/crates/api/src/payment_api.rs`: create, get, confirm, capture, refund
  (done, capture/refund do not dispatch connector tasks).
- Cancel, sync, list attempts, refund retrieval, mandate, payout, dispute handlers (planned).
- `idempotency_keys` table and create-key recording (table done, full wiring planned).
- Payment event audit table (planned).
- Scheduled expiry and reconciliation jobs (planned).
- Coarse outcome extension and worker result projection (planned).

Gate E:

```
bash tests/payments/lifecycle.sh
bash tests/payments/idempotency.sh
```

The lifecycle test walks every legal transition and rejects every illegal one. The
idempotency test replays create, confirm, capture, and refund with the same key, then reuses
the key with a different body and expects `409`.

### F. Outbox and webhooks

Deliverables:

- PostgreSQL `OutboxStore` (done in `crates/outbox/src/postgres_outbox_store.rs`).
- Outbox dispatcher (done in `crates/outbox/src/outbox_dispatcher.rs`).
- `merchant_webhook_deliveries`, `webhook_delivery_attempts` (schema done).
- Merchant signer and client (done in `crates/webhooks`).
- `app/webhook-dispatcher` (planned).
- Replay endpoint and event catalogue tests (planned).

Gate F:

```
bash tests/payments/outbox.sh
```

Covers commit-to-outbox atomicity, at-least-once delivery, retry schedule, dead letter,
signature verification with a test receiver, replay, and ciphertext body. The test does not
exist yet; only unit tests for the store, dispatcher, and signers exist.

### G. Verification and hardening

Deliverables:

- `tests/payments_e2e.sh` exists and checks routing + Stripe + a mock provider, plus a token
  leak in the server log and task input.
- `tests/payments/blindness.sh` with the full canary matrix (planned).
- `tests/payments/routing_fallback.sh` (planned).
- `tests/payments/idempotency.sh` (planned).
- `tests/payments/load.sh` (planned).
- Failure injection: routing worker down, connector timeout, outbox crash, database failover
  (planned).

Gate G is the release gate. It runs every other gate plus the blindness scan. No file under
`tests/payments/` exists yet.

### Gates

| Gate | Command | Pass condition | Blocking | Current |
|---|---|---|---|---|
| G0 Docs | `markdown-link-check docs/design/payments/*.md` | No broken relative links | yes | passes locally, tool not in CI |
| G1 Schema | `cargo test -p schema && cargo xtask generate && git diff --exit-code` | No drift, migrations parse, all columns generated | yes | drift gate not wired |
| G2 Models | `cargo test -p entities -p api` | `FromRow` compile, OpenAPI valid | yes | generated code compiles |
| G3 Routing | `bash tests/payments/routing_fallback.sh` | Fallback works, tamper rejected, fail closed | yes | test missing, fallback partial |
| G4 Connector | `bash tests/payments/connectors/<name>.sh` | Sandbox operations pass | per row | suite missing |
| G5 Lifecycle | `bash tests/payments/lifecycle.sh` | Legal transitions only, idempotent | yes | test missing |
| G6 Outbox | `bash tests/payments/outbox.sh` | At-least-once, signed, retried | yes | unit tests only |
| G7 Blindness | `bash tests/payments/blindness.sh` | Zero plaintext findings | yes, release blocker | partial check in `tests/payments_e2e.sh`; full suite missing |
| G8 Load | `bash tests/payments/load.sh` | p95 within budget, no leak under load | yes | test missing |
| G9 Canary | manual with one merchant | One live payment, reconciliation clean | yes | not started |

### Blindness gate

Status: partial. `tests/payments_e2e.sh` checks that a payment token does not appear in the
server log or `task_instances.input_ciphertext`. The full canary scan below is not
implemented.

The test must prove four things.

### 1. No plaintext in the control database

Canary values:

| Field | Canary |
|---|---|
| PAN | `4242424242424242` |
| Expiry | `12/30` |
| CVV | `737` |
| Amount | `12345` |
| Currency | `EUR` |
| Email | `blind@example.test` |
| Cardholder | `CANARY HOLDER` |

Procedure:

1. Run a payment through a sandbox connector with the canaries.
2. Dump every text column in the control DB.
3. Search for raw canaries and for their base64 and hex encodings.
4. Assert zero matches outside the encrypted columns' expected ciphertext format.
5. Assert `payment_intents` has no plaintext amount or currency column.

Command shape:

```
pg_dump --data-only --no-owner "$CONTROL_DATABASE_URL" > /tmp/opencode/control.sql
grep -F -e '4242424242424242' -e 'CANARY HOLDER' -e 'blind@example.test' \
  /tmp/opencode/control.sql && exit 1
```

### 2. No plaintext in server logs

Run the full flow with `RUST_LOG=trace`. Search server logs for the canaries, for
`Authorization:` headers, and for provider request bodies. Assert zero matches. The logging
allowlist is ids, task types, status, attempts, durations, and sizes.

### 3. The server cannot decrypt

- Server configuration contains no Signal private key and no connector credential.
- Stop every worker. The server still starts, serves health, and fails payment creation
  closed.
- A task payload remains opaque in the control DB.
- A canary search of server memory is out of scope for CI, but the process must not receive
  the key material that would make decryption possible.

### 4. Routing is not on the server

- Static check: no rule evaluation symbols in `app/server` or `app/crates/api`.
- Runtime check: with the routing worker stopped, the payment create endpoint fails with
  `routing_unavailable`; it does not choose a default connector. The endpoint is not built
  yet, so this check is pending.
- Token check: a token signed by another deployment is rejected.

### Generated-model drift gate

```
cargo xtask generate
git diff --exit-code -- crates/entities/src/generated app/crates/api/src/generated
```

Additional assertions:

- Every file under `generated/` starts with `@generated`.
- Regeneration twice produces identical bytes.
- A migration change without regeneration fails.
- A hand edit under `generated/` is overwritten and fails the diff.
- `ALTER TABLE ADD COLUMN` columns appear in entities.

### Routing fallback gate

Scenario:

| Step | Expected |
|---|---|
| Create plan with branches 0, 1, 2 | plan signed, `branch_count = 3` |
| Branch 0 returns retryable failure | attempt 1 failed, branch 1 task created |
| Branch 1 returns success | intent `succeeded`, attempt 2 succeeded |
| Replay branch 0 result | ignored, no third attempt |
| Tamper `branch_id` in token | rejected, task failed |
| Use expired plan | rejected before task creation |
| Stop routing worker | payment create fails closed |

Assertions on the control DB: `task_instances.branch_index` is 0 then 1, `attempt` counts are
correct, and no plaintext amount appears.

### Per-connector sandbox gate

Each row in [0007](0007-connector-matrix.md) owns a script. Required cases:

1. Authorize with a success test card.
2. Authorize with a decline test card; no retry on a hard decline.
3. Capture full and partial where supported.
4. Void before capture where supported.
5. Refund full and partial where supported.
6. 3DS challenge where supported.
7. Webhook signature verify and event normalization.
8. Duplicate task delivery returns the cached result, one provider call.
9. Timeout after send triggers lookup, not a blind retry.
10. Manifest matches the matrix row.

Scripts skip with an explicit `SKIP` when credentials are absent. A skipped suite cannot
move a matrix row to `sandbox` or `live`.

### Parallel schedule

```
Week  0    1    2    3    4    5    6    7    8    9   10
A     [==]
B          [======]
C               [=========]
E               [============]
F                    [======]
D                    [==================]
G                              [=============]
```

- B must land the schema contract before C, D, E, and F can compile against real types.
- C and E can start against fixture types once B's migration names are frozen.
- D starts with the shared connector crate, then fans out one worker per connector.
- F starts after E's first transition and outbox write exist.
- G runs continuously after the first vertical slice.

### Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Blindness erodes under schedule pressure | Fatal to the product claim | G7 is a release blocker; no exceptions |
| Server cannot validate amounts | Refund and capture edge cases | Worker and provider enforce; analytics flags anomalies |
| Connector SDK differences | Slow connector delivery | Thin shared crate, per-connector tests, fixtures |
| 3DS and wallet flows | Lifecycle complexity | EVENT nodes, one reference implementation, then reuse |
| Provider sandbox limits | Untested rows | Fixtures plus explicit `in progress` status |
| Generated model churn | Review fatigue | Freeze schema names early; regenerate in one commit |
| Routing worker is a new critical path | Payment outage | Fail closed, health checks, no default branch |
| PCI review late | Launch slip | Start scoping with B; vault decision in week 2 |
| Outbox lag at volume | Delayed merchant events | `SKIP LOCKED`, batch size, lag metric, partition later |

### Definition of done

A workstream is done when:

1. Its code is merged behind a feature flag.
2. Its gate command passes on `main`.
3. Its docs are updated with actual status, not planned status.
4. Its metrics are emitted and visible.
5. Its failure mode is tested.
6. It does not add a plaintext field, a server-side rule, or a shared connector process.

The payment system is done for phase 1 when:

- Three connectors pass sandbox suites.
- Routing fallback and token tamper tests pass.
- The blindness scan is clean.
- The generated drift gate is blocking and green.
- One canary merchant completes a live payment, refund, and webhook.
- Reconciliation finds no unexplained state.

## Alternatives

### Big-bang merge

Build every layer in one branch and merge when the full surface works. Rejected: the
blindness and drift gates would run too late, and connector work would block lifecycle work.

### Strict waterfall

Finish schema, then routing, then connectors, then API, then webhooks, with no overlap.
Rejected: the critical path would be twice as long, and connector sandbox work can start as
soon as the manifest and task contract are frozen.

### Buy or fork Hyperswitch

Fastest route to connector coverage, but its server holds plaintext and credentials.
Rejected in [0001](0001-parity-and-scope.md). Revisit only if the blindness requirement is
dropped.

### Outsource connector workers

Contract each provider integration to a partner. Possible for long-tail rows, but the worker
manifest, credential isolation, and sandbox gate still apply. Not a shortcut around the
architecture.

### One shared connector SDK that links all providers

Rejected as a deployment model. A shared library is allowed; one process per connector is
not negotiable.

## Cross-cutting concerns

- **Blindness**: gates G3, G7, and G9 are release blockers. Every workstream must keep the
  canary scan clean, not just the security workstream.
- **Generated models**: workstream B owns the generator, but every other workstream consumes
  its output. A schema change is a cross-team change and needs a regeneration commit.
- **Idempotency**: workstream E owns the table and rules; D and F consume them for provider
  keys and event ids.
- **Observability**: every workstream emits metrics before its gate. No payload labels.
- **Compliance**: PCI scoping starts in week 1, not at launch. A late review can block live
  traffic even when every code gate is green.
- **Coordination**: schema names freeze after week 2. After that, changes go through B and a
  full regeneration.

## Rollout

1. Land docs and the schema contract behind no runtime flag.
2. Ship the generator and drift gate in blocking mode before payment tables accumulate.
3. Ship routing and lifecycle behind `payments_enabled`, default off.
4. Enable Stripe sandbox for internal merchants, then Adyen and Checkout.com.
5. Enable one canary merchant in live mode with a low limit.
6. Expand the merchant allowlist by connector and region.
7. Keep a kill switch per connector and a global `payments_enabled` switch.

Rollback:

- A bad connector release drains that worker and removes it from the manifest; routing stops
  selecting it.
- A bad schema change is fixed forward. Never edit an applied migration.
- A bad routing rule set rolls back to the previous signed version.
- A webhook dispatcher failure leaves rows pending; no event is lost.

## Metrics

| Metric | Target |
|---|---|
| Gate pass rate on `main` | 100 percent |
| Generated drift failures | 0 on `main` |
| Plaintext findings | 0, release blocker |
| Connector rows at sandbox or live | 3 by phase 1, 6 by phase 2 |
| Routing fallback success rate | above 80 percent when branch 0 fails |
| p95 authorize latency | within the connector budget, excluding provider time |
| Outbox delivery success within 1 minute | above 99 percent |
| Idempotent replay correctness | 100 percent in tests |
| Time from connector `in progress` to `sandbox` | under 3 weeks per row |
| Canary reconciliation mismatches | 0 |

## Open questions

1. Which workstream owns the payment workflow templates: C or E?
2. Do we need a `app/crates/payments` domain crate, or do actions stay in `app/crates/api`?
3. Which CI provider runs the PostgreSQL-backed gates, and what is the runtime budget?
4. Do connector sandbox credentials live in CI secrets or a staging runner?
5. Who signs off on the blindness exception for plaintext webhooks, if one is ever allowed?
6. What is the rollback plan for a bad migration after payment data exists?
