# 0001 — Parity and scope

Status: planned. No payment domain code exists. This document fixes the surface and the
provider list before schema or worker work starts.

## Objective

Reach Hyperswitch feature parity at the resource and lifecycle level for card, wallet,
bank-transfer, and BNPL payments, with every connector implemented as an isolated worker and
no plaintext payment data on the server.

Parity means: the same resources, the same operations, the same lifecycle transitions, and
the same webhook semantics. It does not mean byte-compatible request or response bodies. A
compatibility shim can be added later without changing the core.

## Background

Hyperswitch is an open-source payment switch: one API in front of many processors, with
routing, retries, refunds, disputes, payouts, mandates, and webhooks. Its server holds
payment data and connector credentials. That trust model conflicts with this repository's
blind orchestration model, where the server only moves ciphertext and signed control
metadata.

The existing platform already provides the pieces a blind switch needs:

- `crates/schema` and `crates/generators` turn SQL migrations into artifacts.
- `crates/signal` and `crates/crypto` provide sealed client-to-worker messages.
- `crates/orchestrator` runs a DAG over control metadata and verifies `ControlToken`.
- `crates/outbox` provides transactional event rows.
- `crates/webhooks` signs worker result posts.

What is missing is the payment domain: tables, routing worker, connector workers, lifecycle
API, and merchant webhook dispatcher.

## Goals

1. Cover the full Hyperswitch surface listed below, with explicit status per domain.
2. Target every connector family in the provider list, in waves. "All connectors targeted"
   means each has a row in [0007](0007-connector-matrix.md), not that all ship at once.
3. Keep the four hard rules from the [README](README.md) true at every phase.
4. Make each domain independently shippable behind a feature flag.
5. Produce a stable public API for payments, refunds, and webhooks before adding long-tail
   connectors.

## Non-goals

- Card issuing, stored value accounts, or wallet balances.
- Merchant KYC, underwriting, or onboarding review.
- A fraud scoring model. Rule hooks and provider fraud tools are in scope; a model is not.
- Direct crypto custody or exchange. A licensed on/off-ramp partner may be added later.
- A merchant dashboard UI in this phase. The API and webhooks ship first.
- Byte-for-byte Hyperswitch API compatibility.
- Becoming a card acquirer or a payment institution. The system routes to licensed
  providers; it does not take on settlement risk.

## Design

### Surface

| Domain | Operations | Control tables | Status |
|---|---|---|---|
| Payments | create, confirm, capture, cancel, sync, list attempts | `payment_intents`, `payment_attempts` | planned |
| Payment methods | tokenize, list, retrieve, delete, set default | `payment_methods` | planned |
| Customers | create, retrieve, update, delete, list methods | `customers` | planned |
| Mandates | create, retrieve, revoke, list | `mandates` | planned |
| Refunds | create full or partial, retrieve, sync, list | `refunds` | planned |
| Disputes | list, retrieve, submit evidence, accept | `disputes` | planned |
| Payouts | create, retrieve, cancel, sync, list | `payouts` | planned |
| Routing | rule set CRUD, plan, next, decision audit | `routing_rule_sets`, `decisions` | planned |
| Webhooks | endpoint CRUD, event catalogue, delivery log, replay | `webhook_endpoints`, `outbox` | outbox partly implemented |
| API keys | create, list, revoke | `api_keys` | implemented |
| Merchant accounts | create, retrieve, update, profile and connector bindings | `merchant_accounts`, `merchant_profiles` | planned |
| Analytics | payment, attempt, refund, dispute, connector metrics | worker replica | planned |

#### Payments

Payment intent is the merchant-facing resource. Payment attempt is one connector call.
One intent may have several attempts across routing fallback, 3DS retry, or manual retry.
Amount is stored in minor units as `BIGINT`. Currency is ISO 4217 uppercase. Both live in
ciphertext on the control plane; see [0003](0003-blind-routing.md).

Capture methods: automatic and manual. Confirmation methods: automatic and manual. Partial
capture and multiple partial captures are in scope if the connector manifest allows them.

#### Payment methods

A payment method is an opaque token plus method type and metadata. Card data is sealed by
the client to a vault or connector worker, never sent to the server. The control plane stores
the token, method type, connector binding, and revocation status. Network tokens and
provider tokens are preferred over raw PAN storage. Raw PAN storage is deferred until a
dedicated vault design passes PCI review.

#### Customers and mandates

Customers hold merchant-scoped profile data as ciphertext. Mandates hold a provider mandate
reference and status, plus a sealed mandate payload. Recurring charges reference the mandate
id and never re-send the original payment method.

#### Refunds and disputes

Refunds reference a payment intent and attempt, with a unique provider idempotency key.
Disputes arrive from connector webhooks or a sync job. Evidence files are encrypted
client-side, stored in object storage, and referenced by ciphertext key in the control DB.

#### Payouts

Payouts use the same worker and routing model as payments, with a separate task namespace
suffix and separate provider capability flags. Balance and settlement reporting are
provider-reported, not computed by the server.

#### Routing

Rule sets are versioned, signed, and evaluated only by `apps/routing-worker`. The control
plane stores rule-set metadata and signed decisions, not rule bodies in plaintext.

#### Webhooks

Merchant webhooks are at-least-once, signed, and replayable. Event payloads are ciphertext to
the merchant endpoint key. The dispatcher forwards bytes without decrypting them.

#### Analytics

Analytics run on a worker-owned replica. The control server may proxy aggregate queries, but
it does not store plaintext amounts or currencies. This keeps dashboards possible without
breaking blindness.

### Provider families

All rows are targeted. Wave assignment is delivery order, not a scope cut. No connector is
implemented today; `apps/connector-stripe/src/main.rs` is a stub.

| Family | Connectors | Wave | Notes |
|---|---|---|---|
| Card acquirers and gateways | Stripe, Adyen, Checkout.com, Braintree, PayPal, Square, Worldpay, Authorize.net, Nuvei, Rapyd, Shift4, Mollie | 1-3 | Cards, wallets, local methods, refunds, partial capture |
| Wallets | Apple Pay, Google Pay | 2 | Wallet token flows through a card connector; no standalone PSP contract |
| BNPL | Klarna, Affirm | 3 | Separate authorize and capture semantics; market-specific currencies |
| Bank transfer | ACH (USD, US), SEPA Credit Transfer and SEPA Direct Debit (EUR, SEPA), Faster Payments (GBP, UK), PAD (CAD, CA) | 3 | Often delivered through a card connector first, direct rails later |
| Crypto on/off-ramp | Licensed partner only | deferred | No custody, no exchange, no token issuance |

Wave 1: Stripe, Adyen, Checkout.com. Wave 2: Braintree, PayPal, Square, Apple Pay, Google
Pay. Wave 3: Worldpay, Authorize.net, Nuvei, Rapyd, Shift4, Mollie, Klarna, Affirm, bank
transfer. Crypto stays deferred until a licensed partner and a compliance review exist.

### Parity decisions

1. Resource ids are ULIDs/UUIDv7 with prefixes in the API (`pi_`, `pa_`, `re_`, `dp_`,
   `po_`, `ma_`, `pm_`, `cus_`). Storage uses `UUID`.
2. Status strings match Hyperswitch where the meaning is identical. The lifecycle table in
   [0005](0005-payment-lifecycle.md) is authoritative.
3. Errors use a stable machine code plus a human message. Connector errors are normalized
   into a shared enum; raw provider payloads stay inside the connector worker.
4. Metadata is merchant-defined JSON, encrypted. It is never used for routing on the server.
5. API versioning is path-based (`/v1`). Breaking changes get `/v2`; additive fields do not.
6. Timestamps are UTC, RFC 3339 at the edge, `TIMESTAMPTZ` in storage.

## Alternatives

### Fork Hyperswitch

Fastest path to connector coverage. Rejected: its server holds PANs and connector secrets,
which violates hard rule 1. Rewriting its data path is larger than building the surface we
need, and it would import a second schema and migration system.

### Wrap Hyperswitch behind a blind proxy

The proxy could encrypt request bodies and let Hyperswitch decrypt. Rejected: the wrapped
server still sees plaintext, so the blindness claim becomes false. It also adds a second
control plane and a second webhook system.

### Single aggregator only

Use one provider such as Stripe for everything. Rejected: no routing, no fallback, no
coverage for merchants who need Adyen or local rails, and a single point of failure.

### Build domain by domain on the existing platform

Chosen. The platform already provides sealed transport, DAG execution, signed control
tokens, and SQL-first generation. The work is payment schema, routing rules, connector
workers, and lifecycle semantics.

## Cross-cutting concerns

- **Blindness**: every payload column is ciphertext. Amount and currency are ciphertext to
  the server. Routing metadata is sealed to the routing worker. See [0003](0003-blind-routing.md).
- **PCI scope**: the server must stay outside the card-data environment. Card data goes
  from client SDK to vault or connector worker. A PCI review is a release gate before live
  card traffic.
- **Idempotency**: every mutating endpoint accepts `Idempotency-Key`. Worker calls use a
  stable provider key derived from intent, attempt, and operation. See [0005](0005-payment-lifecycle.md).
- **Money**: `BIGINT` minor units plus ISO 4217. No floats. Zero-decimal currencies are
  handled by the connector worker, not the server.
- **Multi-tenancy**: every resource is scoped to a merchant account. API keys are hashed and
  scoped. Cross-tenant reads return 404, not 403.
- **Data residency**: connector and worker deployment can be region-pinned; the control
  plane stores only ciphertext and routing metadata.
- **Observability**: metrics and traces carry ids, task types, status, and durations. They
  never carry payload fields.
- **Rate limits**: per merchant and per endpoint. Provider rate limits are enforced inside
  the connector worker.

## Rollout

| Phase | Scope | Exit condition |
|---|---|---|
| 0 | Docs, schema, generator | Generated entities compile; drift gate green |
| 1 | Stripe sandbox: authorize, capture, refund | One payment end to end; blindness test green |
| 2 | Routing worker and fallback | First branch fails, second succeeds, token tamper rejected |
| 3 | Adyen and Checkout.com | Same lifecycle across three connectors |
| 4 | Wallets, BNPL, bank transfer | Manifest-driven routing across method types |
| 5 | Payouts, disputes, mandates | Full surface behind flags |
| 6 | Long-tail connectors | Matrix rows reach implemented |

## Metrics

- Authorization success rate per connector and method.
- p50/p95 latency per operation, split into queue, routing, connector, and webhook.
- Routing fallback rate and fallback success rate.
- Connector error rate by normalized code.
- Webhook delivery success rate and p95 delivery delay.
- Generated-artifact drift count; target zero.
- Plaintext findings in control DB or logs; target zero, release blocker.
- Refund and dispute resolution time.

## Open questions

1. Do we need a dedicated vault service before the first card connector, or can the
   connector worker own provider tokens only?
2. Which PCI level and SAQ apply to the client SDK and the connector workers?
3. Do Apple Pay and Google Pay need merchant certificate handling in the control plane, or
   can it stay in the connector worker?
4. Are payouts in scope before a sponsor-bank or payout-license partner is signed?
5. How long do we retain dispute evidence, and in which region?
6. Do we expose a Hyperswitch-compatible API shim, or only a migration guide?
7. Which analytics aggregates may the server proxy without holding plaintext amounts?
8. Is crypto on/off-ramp ever in scope, or does it stay permanently deferred?
