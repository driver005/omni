# 0006 — Webhooks and outbox

Status: partly implemented. `crates/outbox` provides an in-memory store, traits, and an
ordered drainer. `crates/webhooks` signs worker result posts. The SQL outbox store, merchant
dispatcher, delivery table, and merchant signature scheme are planned.

## Objective

Deliver two distinct event paths without breaking blindness:

1. Worker to server: a signed result post that closes a task.
2. Server to merchant: an at-least-once, signed, replayable webhook drained from a
   transactional outbox.

The server never decrypts a merchant payload. The dispatcher forwards ciphertext and signs
the bytes it forwards.

## Background

Today a worker posts `ResultRequest` to `/v1/tasks/{id}/result`. `WebhookSigner` signs the
canonical fields with HMAC-SHA256 and `WebhookClient` delivers with one retry. That path is
internal and stays.

The outbox table exists in `crates/migrations/sql/0002_outbox.sql` with `id`, `topic`,
`payload_ciphertext`, `created_at`, `dispatched_at`. `crates/outbox` can append, list, and
mark dispatched, but there is no PostgreSQL store and no dispatcher binary.

Merchant webhooks need more than the current table: attempts, next attempt time, endpoint,
and dead-letter state.

## Goals

1. One transaction writes the state change and the event that announces it.
2. At-least-once delivery with bounded exponential backoff.
3. A signature scheme a merchant can verify without calling the API.
4. Ciphertext payloads by default; the dispatcher never decrypts.
5. A replay endpoint and a delivery log.
6. Event ids stable across retries and replays.

## Non-goals

- Exactly-once delivery. At-least-once plus merchant deduplication is the contract.
- Ordered delivery across different merchants or aggregates. Order is preserved per endpoint
  and aggregate only.
- Plaintext merchant payloads by default. A plaintext mode would break the blindness claim
  and needs a separate review.
- A message broker. PostgreSQL outbox plus `SKIP LOCKED` is enough for this phase.
- Webhook transformation or mapping per merchant in v1.

## Design

### Path 1: worker to server result

Existing and implemented:

```
POST /v1/tasks/{id}/result
Content-Type: application/json

{
  "task_id": "...",
  "success": true,
  "output_ciphertext": "...",
  "output_key_id": "...",
  "control_token": { "branch_id": 0, "branch_count": 3, "mac": "..." },
  "signature": "<hex hmac>"
}
```

Canonical signing input is length-prefixed in this order: `task_id`, `success`,
`output_ciphertext`, `output_key_id`, then every control token field including its `mac`.
See `crates/webhooks/src/webhook_signer.rs`.

Rules:

- The server verifies the signature before reading any field.
- A failed verification is `401` and the task stays leased until it expires.
- Duplicate posts for a terminal task are acknowledged and ignored; the DAG advances once.
- The worker retries once on transport error. The orchestrator's lease redelivery is the
  real retry mechanism.
- This signature is internal. It is not the merchant webhook signature.

### Path 2: server to merchant

```
BEGIN;
  UPDATE payment_intents SET status = ..., version = version + 1 WHERE id = ...;
  INSERT INTO outbox (id, topic, payload_ciphertext, aggregate_id, created_at)
    VALUES (...);
COMMIT;
```

A dispatcher drains the outbox and fans out to merchant endpoints:

```
outbox row
  -> resolve endpoints for merchant and event type
  -> insert webhook_deliveries rows (one per endpoint)
  -> POST ciphertext body to endpoint
  -> mark delivery succeeded, or schedule retry
```

Fan-out and delivery rows are created in one transaction. A merchant with three endpoints
gets three independent retry schedules.

### Schema changes

Planned migration `0005_webhooks.sql` (or the next free number):

```sql
ALTER TABLE outbox
    ADD COLUMN aggregate_id UUID,
    ADD COLUMN attempts INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN next_attempt_at TIMESTAMPTZ,
    ADD COLUMN last_error_code TEXT,
    ADD COLUMN dead_lettered_at TIMESTAMPTZ;

CREATE INDEX outbox_next_attempt_idx
    ON outbox (next_attempt_at)
    WHERE dispatched_at IS NULL AND dead_lettered_at IS NULL;

CREATE TABLE webhook_endpoints (
    id                UUID PRIMARY KEY,
    merchant_account_id UUID NOT NULL,
    url               TEXT NOT NULL,
    description       TEXT,
    event_types       TEXT[] NOT NULL,
    key_id            TEXT NOT NULL,
    status            TEXT NOT NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    disabled_at       TIMESTAMPTZ
);

CREATE TABLE webhook_deliveries (
    id                UUID PRIMARY KEY,
    event_id          UUID NOT NULL,
    endpoint_id       UUID NOT NULL REFERENCES webhook_endpoints (id),
    status            TEXT NOT NULL,
    attempts          INTEGER NOT NULL DEFAULT 0,
    next_attempt_at   TIMESTAMPTZ,
    response_status   INTEGER,
    last_error_code   TEXT,
    delivered_at      TIMESTAMPTZ,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX webhook_deliveries_pending_idx
    ON webhook_deliveries (next_attempt_at)
    WHERE status = 'pending';
```

`outbox.topic` carries the event type. `outbox.id` is the event id used in signatures. The
existing `payload_ciphertext` stays the only payload column.

### Payload envelope

```json
{
  "id": "evt_01J...",
  "type": "payment_intent.succeeded",
  "created_at": "2026-12-07T12:00:00Z",
  "api_version": "v1",
  "data_ciphertext": "<base64>",
  "key_id": "whkey_...",
  "alg": "x25519-xchacha20poly1305"
}
```

- `type`, `id`, and timestamps are not payment data and stay plaintext.
- `data_ciphertext` is sealed to the endpoint's public key. The merchant SDK decrypts it.
- The dispatcher treats `data_ciphertext` as opaque bytes. It does not have the private key.
- A merchant that wants plaintext runs its own decryptor after verifying the signature. The
  server and dispatcher still never decrypt.
- Payloads are padded to 1 KiB buckets before sealing to reduce size leakage.

### Merchant signature

Headers:

```
X-Omni-Event-Id: evt_01J...
X-Omni-Event-Type: payment_intent.succeeded
X-Omni-Timestamp: 1796654400
X-Omni-Key-Id: whkey_...
X-Omni-Signature: t=1796654400,v1=<hex hmac>
Content-Type: application/json
```

Canonical string:

```
<event_id>.<timestamp>.<raw_body>
```

Signature: HMAC-SHA256 with the endpoint secret, hex encoded.

Verification rules for merchants:

1. Reject if `abs(now - t) > 300` seconds.
2. Recompute HMAC over the exact raw body bytes. Do not parse and re-serialize.
3. Compare in constant time.
4. Deduplicate on `X-Omni-Event-Id`.
5. Return `2xx` only after durable enqueue.

Rotation: two active secrets per endpoint, each with a key id. The dispatcher sends one
`v1=` value for the current key. During rotation it sends two comma-separated values:
`v1=<new>,v1=<old>`. The old key is removed after 24 hours.

Endpoint secrets live in the dispatcher's secret store keyed by `key_id`. The control DB
stores the key id, not the secret.

### Dispatcher

Planned binary: `apps/webhook-dispatcher`.

Loop:

1. Claim a batch of due outbox rows with `FOR UPDATE SKIP LOCKED`, ordered by `created_at`.
2. For each event, resolve matching enabled endpoints.
3. Insert missing `webhook_deliveries` rows.
4. Claim due deliveries for this dispatcher.
5. POST with a 10-second timeout, no redirects, HTTPS only.
6. On `2xx`: mark delivered.
7. On `408`, `429`, `5xx`, or transport error: schedule retry.
8. On other `4xx`: mark failed permanently and record the code. `410` disables the endpoint
   after three consecutive responses.
9. On exhaustion: move to dead letter.

Isolation:

- One dispatcher per region or shard. `SKIP LOCKED` allows horizontal scale.
- Per-endpoint concurrency is one by default, to preserve order. A merchant can opt into
  higher concurrency if it accepts reordering.
- The dispatcher has no provider credentials and no payment private keys.
- It may hold endpoint signing secrets and the endpoint public keys.

### Retry and backoff

| Attempt | Delay |
|---|---|
| 1 | 1 second |
| 2 | 5 seconds |
| 3 | 30 seconds |
| 4 | 2 minutes |
| 5 | 10 minutes |
| 6 | 30 minutes |
| 7 | 1 hour |
| 8 | 6 hours |

- Jitter plus or minus 20 percent.
- Maximum age 24 hours, then dead letter.
- Retry budget per endpoint: if the last 20 deliveries all fail, pause the endpoint and emit
  an internal alert. Resume after a successful test delivery or manual enable.
- Backoff state is persisted in `webhook_deliveries.next_attempt_at`.

### Ordering

- Order is preserved per `(merchant_account_id, aggregate_id)`.
- A failed event blocks later events for the same aggregate at the same endpoint. Other
  aggregates continue.
- Cross-aggregate order is not guaranteed.
- A replay creates a new delivery row with the same event id; merchants deduplicate.

### Replay

`POST /v1/webhook_endpoints/{id}/replay` with `{ "event_id": "..." }`:

- Requires an API key with webhook admin scope.
- Reuses the stored ciphertext. It does not recompute the event.
- Creates a delivery row with `attempts = 0`.
- Returns the delivery id.

`GET /v1/webhook_endpoints/{id}/deliveries` lists delivery status, attempts, response status,
and last error code. It never returns the payload.

### Event catalogue

| Event type | Emitted when | Data (encrypted) |
|---|---|---|
| `payment_intent.created` | intent row created | amount, currency, method, metadata |
| `payment_intent.requires_action` | 3DS or wallet challenge | challenge context, return URL |
| `payment_intent.authorized` | authorization approved | auth code, provider reference |
| `payment_intent.capture_requested` | capture task created | capture amount |
| `payment_intent.succeeded` | capture or auto-capture complete | captured amount, provider reference |
| `payment_intent.partially_captured` | partial capture complete | captured and remaining amount |
| `payment_intent.cancelled` | cancel complete | reason code |
| `payment_intent.failed` | terminal failure | normalized error code |
| `payment_attempt.started` | attempt created | connector, method type |
| `payment_attempt.failed` | attempt failed | normalized error code |
| `refund.created` | refund row created | amount, reason |
| `refund.succeeded` | provider confirms refund | provider reference |
| `refund.failed` | provider rejects refund | normalized error code |
| `dispute.opened` | provider dispute webhook | amount, reason, deadline |
| `dispute.under_review` | evidence started | deadline |
| `dispute.won` | provider verdict | amount |
| `dispute.lost` | provider verdict | amount |
| `dispute.closed` | provider closes | reason code |
| `payout.created` | payout row created | amount, destination |
| `payout.submitted` | provider accepted | provider reference |
| `payout.succeeded` | provider paid | provider reference |
| `payout.failed` | provider failure | normalized error code |
| `payout.reversed` | provider reversal | reason code |
| `mandate.created` | mandate row created | method type, interval |
| `mandate.active` | provider activates | provider reference |
| `mandate.revoked` | mandate revoked | reason code |
| `mandate.expired` | provider expiry | expiry time |
| `customer.created` | customer row created | profile fields |
| `customer.updated` | customer updated | changed fields |
| `payment_method.attached` | method token attached | method type, last4 ciphertext |
| `payment_method.detached` | method removed | token id |

Event names are `<resource>.<past_tense_verb>`. New events require a docs change and a
catalogue test that asserts every emitted topic is listed.

### Failure handling

| Case | Behaviour |
|---|---|
| endpoint URL returns 500 | retry with backoff |
| endpoint times out | retry with backoff |
| endpoint returns 400 | permanent failure, alert merchant |
| endpoint returns 401/403 | permanent failure, alert merchant to fix auth |
| endpoint returns 410 | disable after three occurrences |
| DNS failure | retry, count toward endpoint health |
| payload too large | reject at event creation; cap 256 KiB |
| dispatcher crash mid-post | delivery stays pending, retried; merchant deduplicates |

## Alternatives

### Direct send from the request handler

Rejected: a provider or network failure would fail the payment request or lose the event.
The outbox exists to decouple them.

### Kafka or NATS

Rejected for v1: operational overhead, and PostgreSQL already provides the transactional
guarantee we need. Revisit at high event volume.

### Dispatcher decrypts and sends plaintext

Rejected: the dispatcher would become a payment-data processor. Ciphertext plus merchant SDK
keeps the boundary.

### Exactly-once delivery

Rejected: impossible across an HTTP boundary without merchant participation. At-least-once
plus event ids is the standard contract.

### Server-side signing with a merchant secret in the control DB

Allowed only if the secret is encrypted and the server never decrypts it, which means the
server cannot sign. So signing moves to the dispatcher. This is the chosen split.

## Cross-cutting concerns

- **Blindness**: `payload_ciphertext` is the only payload field. The dispatcher signs bytes it
  cannot read.
- **At-least-once**: merchants must deduplicate by event id.
- **Security**: HTTPS only, no redirects, SSRF allowlist at endpoint registration, 10-second
  timeout, response body capped at 4 KiB and never logged.
- **Observability**: metrics by event type, endpoint, status, attempt, and latency. No
  payload labels.
- **Retention**: delivered rows 30 days, dead letters 90 days, then archive.
- **Replay safety**: replay reuses the stored ciphertext and event id. It cannot create a new
  payment.
- **Compliance**: event payloads may contain personal data; retention and deletion follow the
  merchant contract.

## Rollout

1. Add the outbox columns and delivery tables.
2. Implement a PostgreSQL `OutboxStore` in `crates/database`.
3. Implement `apps/webhook-dispatcher` with one endpoint and one event type.
4. Add signing, retry, and delivery log.
5. Add replay and endpoint management.
6. Add the full event catalogue as lifecycle actions land.

## Metrics

- Events emitted per type.
- Delivery success rate by endpoint and event type.
- p95 delivery delay from commit to first attempt.
- Retry count distribution and dead-letter rate.
- Signature verification failures reported by merchants.
- Endpoint pause events.
- Outbox lag: oldest undelivered row age.

## Open questions

1. Is X25519 sealed box enough for merchant payload encryption, or do we need Signal-style
   forward secrecy for webhooks?
2. Do we support plaintext webhooks for merchants that cannot run the SDK? If yes, who
   accepts the blindness exception?
3. Should delivery rows be partitioned by month from day one?
4. What is the maximum event payload size after padding?
5. Do we need per-event-type endpoint filters, or only a subscription list?
6. How long do dead letters stay replayable?
