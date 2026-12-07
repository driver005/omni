# 0003 — Encrypted relay

Status: Implemented (`relay`, `api::MessageApi`)

## Objective
Store and forward opaque ciphertext with lease semantics; the server never possesses a
key and never parses a payload.

## Goals
- `MessageEnvelope { message_id, model, recipient_key_id, ciphertext, created_at }`.
- Claim/ack/nack/renew with per-claim lease tokens.
- Reject empty or oversized ciphertext and blank routing fields.
- Survive duplicate appends by message id.

## Non-goals
- Server-side filtering, search, or preview of payloads.
- Plaintext fallback.

## Design
`relay::MessageStore` is the port; `InMemoryMessageStore` is the reference implementation
and `database::PgMessageStore` the production one (`messages` table). `api::MessageApi`
validates input and assigns ids and timestamps, then delegates.

## Leakage
Visible: model, recipient key id, message id, ciphertext length, timestamps, attempt count.
Not visible: content, sender identity, message type.

## Cross-cutting
- `max_ciphertext_bytes` is enforced at the API and inside `RelayService`.
- Ack requires a live lease token; expired leases reject ack/nack/renew.
- Nack requeues immediately today; backoff is a follow-up.

## Metrics
- Claim/ack round-trip, stale-lease rejection, duplicate-append idempotency.
