# 0005 — Payment lifecycle

Status: planned. `crates/orchestrator` supports the node kinds referenced here. No payment
state machine or payment table exists.

## Objective

Define the authoritative state machines for payment intents, attempts, refunds, disputes,
payouts, and mandates, map every transition to the DAG or to a custom REST action, and make
mutations idempotent.

## Background

The orchestrator walks a DAG over control metadata. It knows `TASK`, `SWITCH`, `FORK`,
`JOIN`, `DO_WHILE`, `DYNAMIC_FORK`, `SUB_WORKFLOW`, `EVENT`, and `TERMINATE`. It does not
know what a payment is. The payment layer supplies workflow templates, creates tasks, and
projects worker outcomes onto resource status.

The server cannot read amounts or provider responses. It therefore cannot validate amount
arithmetic or derive a status from a provider payload. Two consequences shape this design:

1. The worker returns a coarse, signed outcome code the server can apply to the state
   machine. It does not return amounts or provider fields in plaintext.
2. Amount invariants such as "sum of refunds does not exceed capture" are enforced by the
   connector worker and the provider. The server treats amounts as opaque ciphertext.

## Goals

1. One explicit state machine per resource, with legal transitions and side effects.
2. Every mutating operation is a custom action or a generated CRUD call with an
   `Idempotency-Key`.
3. Fallback and retry are DAG edges, not ad-hoc loops in handler code.
4. Status projection is deterministic and auditable from signed outcomes.
5. No transition requires the server to decrypt a payload.

## Non-goals

- Provider-specific status passthrough. Statuses are normalized.
- Client-side state machines. The server is authoritative for resource status.
- Event sourcing as the primary store. The outbox is an integration log, not the source of
  truth.
- Amount validation on the server. It cannot see amounts.
- A generic workflow builder UI in this phase.

## Design

### Status vocabulary

| Resource | States |
|---|---|
| PaymentIntent | `requires_payment_method`, `requires_confirmation`, `requires_customer_action`, `processing`, `requires_capture`, `partially_captured`, `succeeded`, `failed`, `cancelled` |
| PaymentAttempt | `started`, `authorizing`, `requires_action`, `authorized`, `succeeded`, `failed`, `voided` |
| Refund | `pending`, `succeeded`, `failed`, `cancelled` |
| Dispute | `opened`, `under_review`, `won`, `lost`, `closed`, `warning` |
| Payout | `initiated`, `pending`, `submitted`, `succeeded`, `failed`, `cancelled`, `reversed` |
| Mandate | `pending`, `active`, `paused`, `revoked`, `expired` |

Terminal states: `succeeded`, `failed`, `cancelled` for intents; `succeeded`, `failed`,
`voided` for attempts; `succeeded`, `failed`, `cancelled` for refunds; `won`, `lost`,
`closed` for disputes; `succeeded`, `failed`, `cancelled`, `reversed` for payouts; `revoked`,
`expired` for mandates. A terminal state never transitions except through an explicit reopen
path documented below.

### PaymentIntent

| From | Event | Guard | To | Side effect |
|---|---|---|---|---|
| - | create | amount and currency sealed | `requires_payment_method` | outbox `payment_intent.created` |
| `requires_payment_method` | attach method | method token valid | `requires_confirmation` | none |
| `requires_confirmation` | confirm | route plan valid | `processing` | create attempt, task branch 0 |
| `requires_payment_method` | confirm with method | route plan valid | `processing` | create attempt, task branch 0 |
| `processing` | worker outcome `AUTHORIZED` | capture method manual | `requires_capture` | attempt `authorized` |
| `processing` | worker outcome `AUTHORIZED` | capture method automatic | `processing` | create capture task |
| `processing` | worker outcome `REQUIRES_ACTION` | 3DS or wallet challenge | `requires_customer_action` | attempt `requires_action` |
| `requires_customer_action` | customer returns | challenge completed | `processing` | create authenticate or sync task |
| `requires_customer_action` | challenge fails | - | `failed` | attempt `failed` |
| `processing` | worker outcome `DECLINED` | retryable and branch remains | `processing` | attempt `failed`, next branch |
| `processing` | worker outcome `DECLINED` | no branch remains | `failed` | attempt `failed` |
| `processing` | worker outcome `CAPTURED` | - | `succeeded` | attempt `succeeded` |
| `requires_capture` | capture full | - | `processing` | create capture task |
| `requires_capture` | cancel | - | `cancelled` | create void task |
| `requires_capture` | expire | authorization window elapsed | `cancelled` | create void task |
| `processing` | capture outcome `CAPTURED` | full amount | `succeeded` | attempt `succeeded` |
| `processing` | capture outcome `CAPTURED` | partial amount | `partially_captured` | attempt `succeeded` |
| `partially_captured` | capture remainder | - | `processing` | create capture task |
| `partially_captured` | cancel remainder | - | `succeeded` | none |
| any non-terminal | cancel | no capture yet | `cancelled` | create void or cancel task |
| `failed` | retry | new method or new plan | `requires_payment_method` | new attempt on confirm |

Notes:

- An intent may have many attempts. Fallback attempts share the intent.
- A manual retry after `failed` keeps the same intent id and creates a new attempt.
- A partial capture leaves the intent open until the remainder is captured or cancelled.
- Expiry is a scheduled task per authorization window. The window comes from the connector
  manifest.

### PaymentAttempt

| From | Event | To |
|---|---|---|
| `started` | task claimed | `authorizing` |
| `authorizing` | provider outcome authorized | `authorized` |
| `authorizing` | provider outcome requires action | `requires_action` |
| `authorizing` | provider outcome captured | `succeeded` |
| `authorizing` | provider outcome declined | `failed` |
| `authorizing` | timeout, unknown outcome | `authorizing` until lookup resolves |
| `requires_action` | challenge completed | `authorizing` |
| `requires_action` | challenge failed | `failed` |
| `authorized` | capture task succeeds | `succeeded` |
| `authorized` | void succeeds | `voided` |
| `authorized` | authorization expires | `voided` |

An attempt is immutable after a terminal state. Corrections create a new attempt or a
provider sync, not a mutation of history.

### Refund

| From | Event | To | Side effect |
|---|---|---|---|
| - | create | `pending` | outbox `refund.created`, task `refund` |
| `pending` | worker outcome success | `succeeded` | outbox `refund.succeeded` |
| `pending` | worker outcome decline | `failed` | outbox `refund.failed` |
| `pending` | cancel before dispatch | `cancelled` | outbox `refund.cancelled` |
| `pending` | timeout | `pending` | retry or sync |

Refund amount and reason are ciphertext. The server does not sum refunds. The connector worker
checks the provider balance and the provider rejects an over-refund. The analytics worker can
flag anomalies after the fact.

### Dispute

| From | Event | To |
|---|---|---|
| - | provider dispute webhook | `opened` |
| `opened` | evidence started | `under_review` |
| `opened` | auto-accept | `closed` |
| `under_review` | provider verdict won | `won` |
| `under_review` | provider verdict lost | `lost` |
| `under_review` | provider closes | `closed` |
| `opened` | early warning | `warning` |
| `warning` | evidence submitted | `under_review` |
| `warning` | deadline passes | `lost` |

Evidence files are encrypted client-side and stored in object storage. The control DB stores
the object key ciphertext and the deadline.

### Payout

| From | Event | To |
|---|---|---|
| - | create | `initiated` |
| `initiated` | task claimed | `pending` |
| `pending` | provider accepted | `submitted` |
| `submitted` | provider paid | `succeeded` |
| `submitted` | provider failure | `failed` |
| `initiated` | cancel before dispatch | `cancelled` |
| `succeeded` | provider reversal | `reversed` |

Payouts use a separate connector task namespace suffix and a separate manifest capability.
A payout failure never mutates a payment intent.

### Mandate

| From | Event | To |
|---|---|---|
| - | create | `pending` |
| `pending` | provider active | `active` |
| `active` | merchant pause | `paused` |
| `paused` | merchant resume | `active` |
| `active` | revoke | `revoked` |
| `paused` | revoke | `revoked` |
| `active` | provider expiry | `expired` |

Recurring charges reference an active mandate. A charge against a non-active mandate fails
before a connector task is created.

### DAG mapping

| Operation | Workflow shape | Node kinds |
|---|---|---|
| Authorize, auto capture | `TASK connector.authorize` -> `SWITCH` -> `TASK connector.capture` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Authorize, manual capture | `TASK connector.authorize` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Authorize with fallback | `TASK branch0` -> `SWITCH` -> `TASK branch1` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| 3DS | `TASK authorize` -> `SWITCH` -> `EVENT customer_action` -> `TASK authenticate` -> `JOIN` -> `TERMINATE` | TASK, SWITCH, EVENT, JOIN, TERMINATE |
| Capture | `TASK connector.capture` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Refund | `TASK connector.refund` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Payout | `TASK connector.payout` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Mandate create | `TASK connector.mandate` -> `TERMINATE` | TASK, TERMINATE |
| Dispute evidence | `EVENT dispute_opened` -> `TASK connector.evidence` -> `TERMINATE` | EVENT, TASK, TERMINATE |
| Sync | `DO_WHILE connector.sync` until terminal or 10 iterations | DO_WHILE, TERMINATE |

Rules:

- `FORK` is used only for independent work such as a fraud check and an authorization that
  can run in parallel. It is never used for fallback because parallel branches could charge
  twice.
- `JOIN` uses All, Any, or Quorum(k) as defined in the workflow. A 3DS join uses All.
- `DYNAMIC_FORK` is not used in v1 payment flows. It fits batch payouts later.
- `SUB_WORKFLOW` is used for a retryable refund or a payout batch, not for a single payment.
- `EVENT` waits are bounded by a timeout edge. A customer action that never arrives moves the
  intent to `failed` after the provider window.

### Custom REST actions

Generated CRUD covers table reads and simple writes. Lifecycle actions are hand-written in
`crates/api/src/actions/` against generated models. They are not generated because they are
not table CRUD.

| Method and path | Purpose | Idempotency |
|---|---|---|
| `POST /v1/payments` | create intent | required |
| `POST /v1/payments/{id}/confirm` | confirm and start authorization | required |
| `POST /v1/payments/{id}/capture` | capture authorized amount | required |
| `POST /v1/payments/{id}/cancel` | cancel before capture | required |
| `POST /v1/payments/{id}/sync` | pull provider state | optional |
| `GET /v1/payments/{id}/attempts` | list attempts | n/a |
| `POST /v1/payments/{id}/refund` | convenience refund | required |
| `POST /v1/refunds` | create refund | required |
| `POST /v1/refunds/{id}/sync` | pull refund state | optional |
| `POST /v1/mandates/{id}/revoke` | revoke mandate | required |
| `POST /v1/payouts/{id}/cancel` | cancel payout | required |
| `POST /v1/disputes/{id}/evidence` | submit evidence | required |

Public paths use `/v1/payments`; the storage table is `payment_intents`. The generator needs
a resource alias map (`payment_intents` -> `payments`) so generated list and get routes match
the public name. Until the alias exists, only the custom actions and reads are exposed.

Each action:

1. Authenticates the API key and resolves the merchant account.
2. Checks idempotency.
3. Loads the aggregate and verifies the transition is legal from the current state.
4. Opens a transaction, updates the aggregate with a version check, writes the outbox event,
   and creates the task or workflow.
5. Commits, then returns the resource representation.

A failed transition returns `409 conflict` with `current_status` and `allowed_actions`. It
does not partially write.

### Status projection

The worker returns a signed `ResultRequest` plus a control token. The token's plaintext
fields are control metadata. The planned extension adds a coarse `outcome` value:

```
AUTHORIZED | CAPTURED | REQUIRES_ACTION | DECLINED | PENDING | VOIDED | REFUNDED | FAILED
```

The server applies the outcome to the attempt and then to the intent using the tables above.
It never reads the encrypted provider payload. The encrypted payload is stored for the
merchant and for dispute evidence.

### Idempotency

Table `idempotency_keys` (planned, control DB):

| Column | Type | Notes |
|---|---|---|
| `id` | UUID | primary key |
| `merchant_account_id` | UUID | tenant scope |
| `endpoint` | TEXT | method plus route template |
| `key_hash` | TEXT | SHA-256 of the client key |
| `request_hash` | TEXT | canonical body plus path parameters |
| `status` | TEXT | `in_progress`, `completed`, `failed` |
| `response_status` | INTEGER | HTTP status to replay |
| `resource_id` | UUID | created or mutated resource |
| `expires_at` | TIMESTAMPTZ | retention boundary |
| `created_at` | TIMESTAMPTZ | - |

Rules:

- Unique `(merchant_account_id, endpoint, key_hash)`.
- Same key, same `request_hash`, completed: replay `response_status` and the current
  representation of `resource_id`.
- Same key, different `request_hash`: `409 idempotency_key_reuse`.
- Same key while `in_progress`: `409 idempotency_in_progress` with `Retry-After: 1`.
- Missing key on a mutating payment endpoint: `400 idempotency_key_required`.
- Retention is 24 hours. Payouts and disputes may use 7 days.
- The raw key is never stored or logged, only its hash.
- Provider idempotency keys are derived from intent, attempt, and operation; see
  [0004](0004-connector-workers.md).

### Concurrency

- Aggregates carry `version INTEGER`. Updates use `WHERE id = ? AND version = ?`; a mismatch
  returns `409 concurrent_update`.
- One active transition per aggregate at a time. A transaction locks the aggregate row.
- Task creation is unique per `(workflow_execution_id, node_id, branch_index, iteration)`.
  Duplicate results advance the DAG once.
- Webhook events are deduplicated by provider event id before projection.
- Refund and capture amount checks are delegated to the connector worker and provider. The
  server cannot see amounts and must not pretend to validate them.

### Money and time

- Amounts are `BIGINT` minor units inside ciphertext. No floats anywhere.
- Currency is ISO 4217 uppercase inside ciphertext.
- Zero-decimal currencies are handled by the connector worker.
- All stored timestamps are `TIMESTAMPTZ` in UTC. API timestamps are RFC 3339.
- Authorization expiry is evaluated by a scheduled task, using the provider window.

## Alternatives

### Status derived on the server from provider payloads

Rejected: requires decryption. The server would become a payment-data processor.

### Provider status passthrough

Rejected: every connector would leak its own vocabulary into the public API, and clients
would need per-connector logic.

### Event sourcing as the primary store

Rejected for v1: heavier than needed, and the outbox already provides an integration log.
The aggregate tables plus signed outcomes are enough to audit transitions.

### Handler-local state transitions

Rejected: retries and fallback would diverge across endpoints, and the DAG would not be the
single execution model.

### Server-side amount validation

Rejected: impossible without plaintext. The connector worker and provider are authoritative.

## Cross-cutting concerns

- **Blindness**: statuses and outcomes are control metadata. Amounts, reasons, and provider
  fields stay ciphertext.
- **Audit**: every transition writes a `payment_events` row (planned) with from, to, reason
  code, task id, and timestamp. No payload.
- **Outbox**: transition and event row commit in one transaction.
- **Idempotency**: one table, one rule set, reused by every action.
- **Reconciliation**: a scheduled sync compares provider state with local state. Differences
  create a task, never a direct server update.
- **Failure recovery**: an intent stuck in `processing` beyond the provider timeout is
  reconciled by `sync`, not by a blind retry.
- **API errors**: stable codes, current status, allowed actions. No provider text.

## Rollout

1. Add payment tables and generated models.
2. Implement create, confirm, capture, cancel for one connector.
3. Add the custom action framework and idempotency table.
4. Add 3DS `EVENT` handling.
5. Add refunds, then payouts, disputes, and mandates.
6. Add reconciliation and expiry jobs.

## Metrics

- Transition counts by from/to and resource.
- Illegal transition attempts; target zero outside tests.
- Idempotent replay rate and key-reuse rejections.
- Stuck aggregates older than the provider timeout.
- Sync corrections per day.
- p95 confirm, capture, and refund latency.
- Outcome mismatch between worker and projected status; target zero.

## Open questions

1. Does `outcome` belong in `ControlToken` or in a new signed `TaskOutcome` field on
   `ResultRequest`?
2. Is `failed -> requires_payment_method` a real transition or a new intent? Keeping the
   intent is friendlier for retries but complicates analytics.
3. How many capture attempts may a partially captured intent have?
4. Who owns authorization expiry: a server scheduler or the connector worker?
5. Do we expose `/v1/payment_intents` as an alias, or only `/v1/payments`?
6. How long do we keep `payment_events` and idempotency rows for audit?
7. Can a dispute be reopened after `closed`, or does a new dispute id get created?
