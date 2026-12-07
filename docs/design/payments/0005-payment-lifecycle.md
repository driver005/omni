# 0005 — Payment lifecycle

Status: in progress. `app/crates/payments` implements state machines and blind request DTOs
for intents, attempts, refunds, disputes, payouts, and mandates. `app/crates/api/src/payment_api.rs`
wires create, get, confirm, capture, and refund. Capture and refund update metadata without
dispatching a connector task, and there is no result projection yet. The domain enums and SQL
status strings do not match.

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

SQL status strings are authoritative because they are stored and checked by the database.

| Resource | Target states (SQL) |
|---|---|
| PaymentIntent | `requires_payment_method`, `requires_confirmation`, `requires_customer_action`, `processing`, `requires_capture`, `succeeded`, `canceled`, `failed` |
| PaymentAttempt | `started`, `authentication_pending`, `authorized`, `pending_capture`, `captured`, `voided`, `failed`, `refunded`, `partially_refunded` |
| Refund | `pending`, `requires_action`, `succeeded`, `failed`, `canceled` |
| Dispute | `opened`, `under_review`, `challenged`, `won`, `lost`, `accepted`, `expired` |
| Payout | `requires_confirmation`, `requires_payout_method`, `processing`, `pending`, `succeeded`, `failed`, `canceled`, `reversed` |
| Mandate | `pending`, `active`, `paused`, `revoked`, `expired`, `failed` |

Terminal states: `succeeded`, `failed`, `canceled` for intents; `captured`, `voided`,
`failed`, `refunded` for attempts; `succeeded`, `failed`, `canceled` for refunds; `won`,
`lost`, `accepted`, `expired` for disputes; `succeeded`, `failed`, `canceled`, `reversed` for
payouts; `revoked`, `expired` for mandates. A terminal state never transitions except through
an explicit reopen path documented below.

#### Current implementation divergence

`app/crates/payments` uses uppercase enum strings that do not match the SQL checks:

| Resource | `app/crates/payments` | SQL |
|---|---|---|
| PaymentIntent | `REQUIRES_PAYMENT_METHOD`, `REQUIRES_CONFIRMATION`, `PROCESSING`, `REQUIRES_ACTION`, `AUTHORIZED`, `CAPTURED`, `CANCELLED`, `FAILED` | lowercase, no `AUTHORIZED`/`CAPTURED`, uses `requires_capture` and `succeeded` |
| PaymentAttempt | `STARTED`, `REQUIRES_ACTION`, `AUTHORIZED`, `CAPTURED`, `FAILED`, `CANCELLED` | lowercase, adds `authentication_pending`, `pending_capture`, `voided`, `refunded`, `partially_refunded` |
| Refund | `PENDING`, `SUCCEEDED`, `FAILED` | lowercase, adds `requires_action`, `canceled` |
| Dispute | `OPENED`, `UNDER_REVIEW`, `WON`, `LOST`, `CLOSED` | lowercase, adds `challenged`, `accepted`, `expired` |
| Payout | `PENDING`, `IN_TRANSIT`, `PAID`, `FAILED`, `CANCELLED` | lowercase, adds `requires_confirmation`, `requires_payout_method`, `processing`, `reversed` |
| Mandate | `PENDING`, `ACTIVE`, `REVOKED`, `EXPIRED` | lowercase, adds `paused`, `failed` |

The tables below are the target. Aligning the domain enums to SQL is a prerequisite for
handlers. Until then, any handler that persists a domain status would violate the SQL check.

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
| `processing` | worker outcome `CAPTURED` | - | `succeeded` | attempt `captured` |
| `requires_capture` | capture full | - | `processing` | create capture task |
| `requires_capture` | catch partial capture | - | `requires_capture` | attempt `captured`, intent stays open |
| `requires_capture` | cancel | - | `canceled` | create void task |
| `requires_capture` | expire | authorization window elapsed | `canceled` | create void task |
| `processing` | capture outcome `CAPTURED` | full amount | `succeeded` | attempt `captured` |
| `processing` | capture outcome `CAPTURED` | partial amount | `requires_capture` | attempt `captured`, no partial intent state |
| `requires_capture` | capture remainder | - | `processing` | create capture task |
| `requires_capture` | cancel remainder | - | `succeeded` | none |
| any non-terminal | cancel | no capture yet | `canceled` | create void or cancel task |
| `failed` | retry | new method or new plan | `requires_payment_method` | new attempt on confirm |

Notes:

- An intent may have many attempts. Fallback attempts share the intent.
- A manual retry after `failed` keeps the same intent id and creates a new attempt.
- A partial capture leaves the intent open until the remainder is captured or canceled.
- Expiry is a scheduled task per authorization window. The window comes from the connector
  manifest.

### PaymentAttempt

| From | Event | To |
|---|---|---|
| `started` | task claimed | `authentication_pending` |
| `authentication_pending` | provider outcome authorized | `authorized` |
| `authentication_pending` | provider outcome requires action | `authentication_pending` |
| `authentication_pending` | provider outcome captured | `captured` |
| `authentication_pending` | provider outcome declined | `failed` |
| `authentication_pending` | timeout, unknown outcome | `authentication_pending` until lookup resolves |
| `authorized` | capture requested | `pending_capture` |
| `pending_capture` | capture succeeds | `captured` |
| `authorized` | void succeeds | `voided` |
| `authorized` | authorization expires | `voided` |
| `captured` | partial refund succeeds | `partially_refunded` |
| `captured` | full refund succeeds | `refunded` |

An attempt is immutable after a terminal state. Corrections create a new attempt or a
provider sync, not a mutation of history.

### Refund

| From | Event | To | Side effect |
|---|---|---|---|
| - | create | `pending` | outbox `refund.created`, task `refund` |
| `pending` | worker outcome success | `succeeded` | outbox `refund.succeeded` |
| `pending` | worker outcome decline | `failed` | outbox `refund.failed` |
| `pending` | cancel before dispatch | `canceled` | outbox `refund.canceled` |
| `pending` | provider action required | `requires_action` | outbox `refund.requires_action` |
| `pending` | timeout | `pending` | retry or sync |

Refund amount and reason are ciphertext. The server does not sum refunds. The connector worker
checks the provider balance and the provider rejects an over-refund. The analytics worker can
flag anomalies after the fact.

### Dispute

| From | Event | To |
|---|---|---|
| - | provider dispute webhook | `opened` |
| `opened` | evidence started | `under_review` |
| `opened` | auto-accept | `accepted` |
| `under_review` | provider verdict won | `won` |
| `under_review` | provider verdict lost | `lost` |
| `under_review` | merchant challenges | `challenged` |
| `challenged` | provider verdict won | `won` |
| `challenged` | provider verdict lost | `lost` |
| `opened` | deadline passes | `expired` |

Evidence files are encrypted client-side and stored in object storage. The control DB stores
the object key ciphertext and the deadline.

### Payout

| From | Event | To |
|---|---|---|
| - | create | `requires_confirmation` |
| `requires_confirmation` | confirm with method | `processing` |
| `requires_confirmation` | no payout method | `requires_payout_method` |
| `processing` | provider accepted | `pending` |
| `pending` | provider paid | `succeeded` |
| `pending` | provider failure | `failed` |
| `requires_confirmation` | cancel before dispatch | `canceled` |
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
| any non-terminal | provider failure | `failed` |

Recurring charges reference an active mandate. A charge against a non-active mandate fails
before a connector task is created.

### DAG mapping

| Operation | Workflow shape | Node kinds |
|---|---|---|
| Routing | `TASK route.decide` -> `SWITCH branch_id` -> connector task | TASK, SWITCH |
| Authorize, auto capture | `TASK stripe.authorize` -> `SWITCH` -> `TASK stripe.capture` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Authorize, manual capture | `TASK stripe.authorize` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Authorize with fallback | `TASK branch0` -> `SWITCH` -> `TASK branch1` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE, not wired |
| 3DS | `TASK stripe.authorize` -> `SWITCH` -> `EVENT customer_action` -> `TASK authenticate` -> `JOIN` -> `TERMINATE` | TASK, SWITCH, EVENT, JOIN, TERMINATE |
| Capture | `TASK stripe.capture` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Refund | `TASK stripe.refund` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
| Payout | `TASK stripe.payout` -> `SWITCH` -> `TERMINATE` | TASK, SWITCH, TERMINATE |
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

Status: partial. `app/crates/api/src/payment_api.rs` implements create, get, confirm, capture,
and refund at `/v1/payments` and `/v1/payments/{id}`. Cancel, sync, list attempts, refund
retrieval, mandates, payouts, and disputes are planned. Capture and refund currently update
metadata directly; they do not create connector tasks.

The implemented routes are in `app/crates/api/src/api_operation.rs` and dispatch in
`api_handler.rs`. Lifecycle actions remain hand-written because they are not table CRUD.

| Method and path | Purpose | Idempotency | Status |
|---|---|---|---|
| `POST /v1/payments` | create intent | required | implemented |
| `GET /v1/payments/{id}` | retrieve intent | n/a | implemented |
| `POST /v1/payments/{id}/confirm` | confirm and start authorization | required | implemented |
| `POST /v1/payments/{id}/capture` | capture authorized amount | required | implemented, metadata only |
| `POST /v1/payments/{id}/cancel` | cancel before capture | required | planned |
| `POST /v1/payments/{id}/sync` | pull provider state | optional | implemented |
| `GET /v1/mandates/{id}` | read one mandate | n/a | implemented |
| `POST /v1/payouts` | create payout | required | implemented |
| `GET /v1/payouts/{id}` | read one payout | n/a | implemented |
| `POST /v1/payments/{id}/void` | cancel before capture | required | implemented |
| `GET /v1/payments/{id}/attempts` | list attempts | n/a | implemented |
| `POST /v1/payments/{id}/refund` | convenience refund | required | implemented, metadata only |
| `POST /v1/refunds` | create refund | required | planned |
| `POST /v1/refunds/{id}/sync` | pull refund state | optional | implemented |
| `POST /v1/mandates/{id}/revoke` | revoke mandate | required | implemented |
| `POST /v1/payouts/{id}/cancel` | cancel payout | required | implemented |
| `POST /v1/disputes/{id}/evidence` | submit evidence | required | planned |

Public paths use `/v1/payments`; the storage table is `payment_intents`. The payment API
hand-writes these routes in `api_operation.rs`; a generic generator alias is still planned.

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

Status: not implemented. The worker currently returns `success` plus an encrypted payload.
A connector failure carries `CONNECTOR_ERROR`; a routing failure carries its own machine
code. There is no coarse outcome field yet, so the server cannot project `authorized`,
`captured`, or `requires_action` without decrypting.

The target extension adds a signed outcome value to the control token or result:

```
AUTHORIZED | CAPTURED | REQUIRES_ACTION | DECLINED | PENDING | VOIDED | REFUNDED | FAILED
```

The server applies the outcome to the attempt and then to the intent using the tables above.
It never reads the encrypted provider payload. The encrypted payload is stored for the
merchant and for dispute evidence.

### Idempotency

Table `idempotency_keys` (exists in `0120_payments.sql`):

| Column | Type | Notes |
|---|---|---|
| `id` | UUID | primary key |
| `merchant_id` | UUID | tenant scope |
| `merchant_account_id` | UUID | optional account scope |
| `operation` | TEXT | route or operation name |
| `idempotency_key` | TEXT | client key, stored raw today |
| `request_fingerprint` | TEXT | keyed hash of the request |
| `status` | TEXT | `in_progress`, `completed`, `failed` |
| `response_status` | INTEGER | HTTP status to replay |
| `response_ciphertext` | TEXT | encrypted response body |
| `created_at` | TIMESTAMPTZ | - |
| `completed_at` | TIMESTAMPTZ | - |
| `expires_at` | TIMESTAMPTZ | retention boundary |

Rules:

- Unique `(merchant_id, operation, idempotency_key)`.
- Same key, same `request_fingerprint`, completed: replay `response_status` and
  `response_ciphertext`.
- Same key, different fingerprint: `409 idempotency_key_reuse`.
- Same key while `in_progress`: `409 idempotency_in_progress` with `Retry-After: 1`.
- Missing key on a mutating payment endpoint: `400 idempotency_key_required`.
- Retention is 24 hours. Payouts and disputes may use 7 days.
- The raw key is stored today. The target is to store only its hash; the key is not a secret
  but hashing removes it from logs and dumps.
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

1. Payment tables and generated models: done.
2. Reconcile the `app/crates/payments` enums with the SQL status checks: next.
3. Implement create, confirm, capture, and cancel handlers for Stripe.
4. Add the custom action layer and wire the existing idempotency table.
5. Add 3DS `EVENT` handling.
6. Add refunds, then payouts, disputes, and mandates.
7. Add reconciliation and expiry jobs.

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
3. How many capture attempts may a partially captured intent have, given that there is no
   `partially_captured` intent state in SQL?
4. Who owns authorization expiry: a server scheduler or the connector worker?
5. Do we expose `/v1/payment_intents` as an alias, or only `/v1/payments`?
6. How long do we keep transition history and idempotency rows for audit?
7. Can a dispute be reopened after `accepted` or `expired`, or does a new dispute id get
   created?
8. Which status vocabulary wins: SQL lowercase strings or `app/crates/payments` uppercase enums?
   The current code disagrees and would fail the SQL checks if persisted.
9. Does `PaymentIntentStatus::Authorized` exist as a separate state, or map to
   `requires_capture`?
10. Does `PaymentAttemptStatus::Cancelled` map to SQL `voided` or `failed`?
