# 0006 — Webhooks and outbox

Status: in progress. `crates/outbox` has a PostgreSQL store and a polling dispatcher.
`crates/webhooks` has worker-result signing and merchant-facing signing plus an HTTP client.
The merchant delivery tables exist. No dispatcher binary wires them together yet.

## Objective

Deliver two event paths without breaking blindness:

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
`payload_ciphertext`, `created_at`, `dispatched_at`. `PostgresOutboxStore` appends, reads
pending rows in creation order, and marks a batch dispatched. `OutboxDispatcher` polls and
retries.

Merchant delivery tables exist in `crates/migrations/sql/0190_webhooks.sql`:
`merchant_webhook_deliveries` and `webhook_delivery_attempts`. The dispatcher does not write
them yet.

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

Implemented:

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

Target flow:

```
BEGIN;
  UPDATE payment_intents SET status = ..., updated_at = now() WHERE id = ...;
  INSERT INTO outbox (id, topic, payload_ciphertext, created_at)
    VALUES (...);
COMMIT;
```

A dispatcher drains the outbox, resolves endpoints, and writes per-endpoint delivery rows.
Today the store and dispatcher exist, but the fan-out and delivery-row writer do not.

### Schema

Current `outbox`:

```sql
CREATE TABLE outbox (
    id                 UUID        PRIMARY KEY,
    topic              TEXT        NOT NULL,
    payload_ciphertext TEXT        NOT NULL,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    dispatched_at      TIMESTAMPTZ
);
```

Current `merchant_webhook_deliveries`:

```sql
CREATE TABLE merchant_webhook_deliveries (
    id                  UUID PRIMARY KEY,
    merchant_id         UUID NOT NULL,
    webhook_endpoint_id UUID,
    event_id            TEXT NOT NULL,
    event_type          TEXT NOT NULL,
    status              TEXT NOT NULL DEFAULT 'pending',
    payload_ciphertext  TEXT NOT NULL,
    signature_ciphertext TEXT,
    attempt_count       INTEGER NOT NULL DEFAULT 0,
    next_attempt_at     TIMESTAMPTZ,
    last_error_code     TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    delivered_at        TIMESTAMPTZ
);
```

Current `webhook_delivery_attempts` records `attempt_number`, status, response status,
encrypted response body, error code, duration, and attempt time.

Gaps:

- `outbox` has no `aggregate_id`, `attempts`, `next_attempt_at`, or dead-letter column.
- `OutboxDispatcher` keeps attempts in an in-memory `HashMap`, so a restart resets the retry
  budget.
- No code inserts `merchant_webhook_deliveries` rows from an outbox event.
- No binary runs `OutboxDispatcher` against `PostgresOutboxStore` and a merchant client.

### Payload envelope

Target body:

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
- A merchant that wants plaintext runs its own decryptor after verifying the signature.
- Payloads are padded to 1 KiB buckets before sealing to reduce size leakage.

The current `webhook_endpoints` table stores `url_ciphertext` and `secret_ciphertext`, plus an
`endpoint_fingerprint` for dedupe. It does not yet store an endpoint public key. Adding
`public_key` and `key_id` is required before ciphertext delivery works.

### Merchant signature

Implemented in `crates/webhooks/src/merchant_webhook_signer.rs` and
`merchant_webhook_client.rs`:

Headers:

```
x-event-id: evt_01J...
x-timestamp: 1796654400
x-signature: <lowercase hex hmac-sha256>
content-type: application/json
```

Canonical string:

```
<timestamp>.<raw_body>
```

Signature: HMAC-SHA256 with the endpoint secret, lowercase hex. The verifier rejects a
timestamp older than 300 seconds and compares the MAC in constant time.

Verification rules for merchants:

1. Reject if `abs(now - t) > 300` seconds.
2. Recompute HMAC over the exact raw body bytes. Do not parse and re-serialize.
3. Compare in constant time.
4. Deduplicate on `x-event-id`.
5. Return `2xx` only after durable enqueue.

Rotation: two active secrets per endpoint, each with a key id. The client sends one
`x-signature` for the current secret. A dual-signature header is a target extension.

Endpoint secrets currently live in `webhook_endpoints.secret_ciphertext`; the dispatcher must
decrypt them to sign. That makes the dispatcher a secret holder, not a payment-data
processor. A target split keeps signing keys in the dispatcher's secret store and only a key
id in the control DB.

### Dispatcher

Binary: `app/webhook-dispatcher`. Endpoint registration: `POST`, `GET` and `DELETE` on
`/v1/webhook-endpoints`; the URL and signing secret are sealed with
`APP_WEBHOOK_ENCRYPTION_KEY` and the secret is never returned.

Loop:

1. Claim a batch of due outbox rows with `FOR UPDATE SKIP LOCKED`, ordered by `created_at`.
2. For each event, resolve matching enabled endpoints.
3. Insert `merchant_webhook_deliveries` rows (one per endpoint).
4. Claim due deliveries.
5. POST with a 10-second timeout, no redirects, HTTPS only.
6. On `2xx`: mark delivered and write a `webhook_delivery_attempts` row.
7. On `408`, `429`, `5xx`, or transport error: schedule retry.
8. On other `4xx`: mark failed permanently and record the code. A repeated `410` disables
   the endpoint.
9. On exhaustion: mark `exhausted`; it stays visible for replay.

Current pieces: `PostgresOutboxStore` can append and mark dispatched; `OutboxDispatcher` can
poll, cap attempts, and stop at the first failure; `MerchantWebhookClient` can sign, retry
429/5xx/transport, and refuse other 4xx. These are not connected.

### Retry and backoff

Current `MerchantWebhookClient`:

- Retries 429, 5xx, and transport failures.
- Fails immediately on other 4xx.
- Exponential backoff with a configurable base and cap.
- Reuses one signature across attempts, so a retry is idempotent for the receiver.

Target schedule for durable deliveries:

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
- Maximum age 24 hours, then exhausted.
- Backoff state must be persisted in `merchant_webhook_deliveries.next_attempt_at`; the
  current in-memory map is not sufficient.
- Retry budget per endpoint: if the last 20 deliveries all fail, pause the endpoint and emit
  an internal alert.

### Ordering

- Order is preserved per `(merchant_id, aggregate_id)`.
- A failed event blocks later events for the same aggregate at the same endpoint. Other
  aggregates continue.
- Cross-aggregate order is not guaranteed.
- A replay creates a new delivery row with the same event id; merchants deduplicate.

### Replay

Planned `POST /v1/webhook_endpoints/{id}/replay` with `{ "event_id": "..." }`:

- Requires an API key with webhook admin scope.
- Reuses the stored ciphertext. It does not recompute the event.
- Creates a delivery row with `attempt_count = 0`.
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

The server cannot sign without decrypting the secret, which violates the never-decrypt rule.
Signing belongs in the dispatcher. This is the chosen split.

## Cross-cutting concerns

- **Blindness**: `payload_ciphertext` is the only payload field. The dispatcher signs bytes it
  cannot read if the payload is sealed to the merchant endpoint.
- **At-least-once**: merchants must deduplicate by event id.
- **Security**: HTTPS only, no redirects, SSRF allowlist at endpoint registration, 10-second
  timeout, response body capped and never logged.
- **Observability**: metrics by event type, endpoint, status, attempt, and latency. No
  payload labels.
- **Retention**: delivered rows 30 days, exhausted rows 90 days, then archive.
- **Replay safety**: replay reuses the stored ciphertext and event id. It cannot create a new
  payment.
- **Compliance**: event payloads may contain personal data; retention and deletion follow the
  merchant contract.

## Rollout

1. Add durable attempt and next-attempt columns to `outbox`, or rely on
   `merchant_webhook_deliveries` for retry state.
2. Add endpoint public keys and key ids for sealed payloads.
3. ~~Implement `app/webhook-dispatcher` with one endpoint and one event type.~~ Done: the relay
   drains the outbox, resolves the merchant endpoint (stored ciphertext or environment fallback),
   signs with `crates/webhooks`, retries with backoff, and writes
   `merchant_webhook_deliveries` plus one `webhook_delivery_attempts` row per try.
4. Connect `OutboxDispatcher`, `PostgresOutboxStore`, and `MerchantWebhookClient`.
5. Add replay and delivery-log endpoints.
6. Add the full event catalogue as lifecycle actions land.

## Metrics

- Events emitted per type.
- Delivery success rate by endpoint and event type.
- p95 delivery delay from commit to first attempt.
- Retry count distribution and exhausted rate.
- Signature verification failures reported by merchants.
- Endpoint pause events.
- Outbox lag: oldest undelivered row age.

## Open questions

1. Is X25519 sealed box enough for merchant payload encryption, or do we need Signal-style
   forward secrecy for webhooks?
2. Do we support plaintext webhooks for merchants that cannot run the SDK? If yes, who
   accepts the blindness exception?
3. Should retry state live on `outbox` or only on `merchant_webhook_deliveries`?
4. What is the maximum event payload size after padding?
5. Do we need per-event-type endpoint filters, or only a subscription list?
6. How long do exhausted deliveries stay replayable?
7. Does the dispatcher hold endpoint secrets, or does a separate signer service?
