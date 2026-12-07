# 0004 — Connector workers

Status: implemented. `app/connector` (package `connectors`) holds the connector trait, manifest,
error taxonomy and HTTP transport in `src/core`, the shared worker runtime in `src/runtime`, and one
module per provider in `src/providers/<provider>` with a five-line binary in `src/bin`.
implement the worker loop for each. Manifest publication, heartbeat, replay cache, and
rotation are not implemented.

## Objective

Define one process contract for every connector: how it boots, publishes keys, claims
namespaced tasks, decrypts, calls the provider, encrypts the result, and signs the result
webhook. Credentials never leave the process.

## Background

`app/worker` implements the generic loop: publish a Signal prekey bundle, claim tasks by
`task_types`, decrypt with X3DH plus the double ratchet, execute, encrypt to `result_key_id`,
sign a `ResultRequest`, and post it. `crates/signal`, `crates/crypto`, `crates/webhooks`, and
`crates/contracts` provide the primitives.

A connector worker is that loop plus three things:

1. A provider client with credentials held only in the process.
2. A manifest that tells routing what the connector can do.
3. A strict error taxonomy and idempotency discipline per provider operation.

Stripe, Square, Adyen, Checkout.com, PayPal, and Braintree are the reference
implementations. They prove the process split, not the full manifest or rotation design.

## Goals

1. One connector per process, one task namespace, one manifest.
2. Credentials in the worker only; never in the control DB, server config, or logs.
3. Deterministic task types and operation names across connectors.
4. Safe retry and replay: no double capture, no double refund.
5. Health and rotation that routing can consume without seeing payment data.
6. A manifest format that routing can filter on without connector-specific code.

## Non-goals

- A shared provider SDK that all connectors link. Shared HTTP and signing helpers are fine;
  provider logic stays in its own app.
- Dynamic loading of connector code into the server.
- A connector marketplace in this phase.
- Provider SDKs that require plaintext card data in the server. Card data goes to the worker
  only when the worker is the vault or the connector requires direct card fields.
- Cross-connector business logic. Normalization happens in the worker; aggregation happens in
  the orchestrator.

## Design

### Process lifecycle

Current connector flow (Stripe paths shown):

```
BOOT
  load shared settings and [stripe] settings
  build reqwest client
  generate Signal identity, signed prekey, one-time prekeys
  publish prekey bundle        POST /v1/keys/{key_id}
  build StripeConnector from STRIPE_SECRET_KEY
READY
  claim loop                   POST /v1/tasks/claim
  execute claimed tasks
  post signed result           POST /v1/tasks/{id}/result
SHUTDOWN
  stop claiming on Ctrl-C
```

Target additions:

```
  publish manifest             POST /v1/connectors/{name}/manifest
  heartbeat every 10s          POST /v1/connectors/{name}/heartbeat
DRAINING
  stop claiming, finish in-flight tasks, keep heartbeat
  deregister after the last lease expires
```

Failure to publish keys is fatal. Failure to publish a manifest is fatal once manifests are
required for routing.

### Task types

Every connector owns a prefix. The current closed verb set is:

| Task type | Operation | Provider call |
|---|---|---|
| `stripe.authorize` | authorize or authorize+capture | PaymentIntent create |
| `stripe.capture` | capture | PaymentIntent capture |
| `stripe.void` | void or cancel | PaymentIntent cancel |
| `stripe.refund` | full or partial refund | Refund create |
| `stripe.payout` | payout | Stripe payout |
| `square.authorize` | authorize | Square payment |
| `square.capture` | capture | Square payment |
| `square.void` | cancel | Square payment |
| `square.refund` | refund | Square refund |
| `adyen.authorize` | authorize | Adyen payment |
| `checkout.authorize` | authorize | Checkout.com payment |
| `paypal.authorize` | authorize | PayPal order |
| `braintree.authorize` | authorize | Braintree transaction |
| ... | ... | planned |

Rules:

- The prefix is the connector key from the matrix in [0007](0007-connector-matrix.md).
- The verb set is closed. A connector that needs a new verb adds it to `TaskOperation` and
  the manifest, not an ad-hoc string.
- A worker config lists only exact task types it can serve. No wildcards.
- The server dispatches by task type. It never inspects provider-specific fields.
- `*.webhook` is planned for provider events. It is not implemented.

`src/providers/stripe/mod.rs` is the source of truth for Stripe task types; `Provider::OPERATIONS`
derives them.
Unknown task types are rejected before any provider call.

### Manifest

Current `ConnectorManifest` in `app/connector/src/core/connector_manifest.rs`:

| Field | Type | Notes |
|---|---|---|
| `id` | string | connector key, for example `stripe` |
| `display_name` | string | operator label |
| `currencies` | string list | uppercase ISO 4217 |
| `countries` | string list | uppercase ISO 3166 alpha-2 |
| `capabilities` | `Capability` list | authorize, capture, void, refund, payout, mandate, dispute |
| `sandbox` | bool | sandbox flag |

The builder rejects empty lists, duplicate currencies or countries, and an empty id or
display name. `Connector::manifest()` exposes it.

Target manifest extension, not implemented:

```json
{
  "connector": "stripe",
  "display_name": "Stripe",
  "manifest_version": 1,
  "sdk_version": "2026-12-01",
  "task_namespace": "stripe",
  "operations": ["authorize", "capture", "void", "refund", "payout", "webhook"],
  "capabilities": {
    "partial_capture": true,
    "multiple_partial_captures": true,
    "partial_refund": true,
    "void_after_capture": false,
    "3ds": true,
    "network_tokens": true,
    "stored_credentials": true,
    "payouts": true,
    "disputes": false,
    "mandates": false
  },
  "payment_methods": ["card", "apple_pay", "google_pay"],
  "currencies": ["USD", "EUR", "GBP", "CAD", "AUD", "CHF", "SEK", "NOK", "DKK", "JPY", "SGD", "HKD", "NZD"],
  "countries": ["US", "GB", "DE", "FR", "NL", "IE", "ES", "IT", "CA", "AU", "NZ", "SG", "HK", "JP"],
  "modes": ["sandbox", "live"],
  "limits": { "min_minor": 50, "max_minor": 99999999 },
  "signature": "<ed25519 over manifest hash>",
  "manifest_hash": "<sha256>"
}
```

Rules:

- `currencies` is the authoritative list for that connector build. Routing does not keep a
  second copy.
- `countries` is the set of merchant or transaction countries the connector accepts.
- `modes` separates sandbox from live. A sandbox worker can never claim a live task.
- `capabilities` drives eligibility. A missing capability means the branch is not planned.
- `manifest_hash` is stored on every route decision, so a mid-flight capability change
  invalidates the plan.
- The server stores the manifest as routing metadata. It contains no credentials.

### Execute one task

Current connector flow (Stripe paths shown):

1. Claim returns `TaskView` with `input_ciphertext`, `input_key_id`, `result_key_id`,
   `task_type`, `attempt`, `branch_index`.
2. Open the Signal session. A prekey message creates the session; a normal message uses the
   stored session.
3. Decrypt in memory and parse `ConnectorRequest`:
   `{ idempotency_key, amount_minor, currency, payment_method_token, metadata }`.
4. `TaskDispatcher` maps `TaskOperation` to `Connector::authorize`, `capture`, `void`,
   `refund`, or `payout`.
5. The Stripe client sends a form-encoded request with `Authorization: Bearer` and the
   caller's `Idempotency-Key`.
6. The provider response becomes `ConnectorResponse { provider_reference, status, raw }`.
7. The raw response is encrypted to `task.result_key_id` as a fresh Signal prekey message.
8. `ResultMapper` builds a `ResultRequest`. Success carries the ciphertext. Failure carries
   `CONNECTOR_ERROR` in a signed `ControlToken`; provider text never crosses.
9. The worker posts to `/v1/tasks/{id}/result`.

The server never receives the provider response, the normalized status in plaintext, or any
field from the payload.

### Credentials

| Rule | Detail |
|---|---|
| Location | `STRIPE_SECRET_KEY`, or `[stripe]` in the app config file, or a secret manager sidecar |
| Control DB | `connector_credentials_ciphertext` exists, but the worker does not read it yet |
| Server config | no connector credential fields |
| Logs | no secret values, no Authorization headers, no provider request bodies |
| Modes | sandbox and live use different processes and different credentials |
| Rotation | two active credentials during a 24-hour overlap; new key first, old key retired |
| Scope | one credential set per merchant account per connector where the provider supports it |
| Memory | zeroize on drop where the SDK allows; disable core dumps |

`StripeSettings` has a redacting `Debug` implementation and a `validate` method that rejects a
missing key. The key is held as a `String`; a zeroizing wrapper is a target improvement.

### Error taxonomy

`ConnectorError` carries a stable `code`, a provider `message`, and `retryable`.

| Class | Examples | Action |
|---|---|---|
| retryable | network error, 429, 5xx, timeout | retry same branch, then next branch |
| unknown outcome | timeout after send, connection reset | query provider by idempotency key, then decide |
| declined | card declined, insufficient funds | fail, no retry |
| invalid request | bad amount, unsupported currency | fail, no retry |
| authentication required | 3DS challenge needed | return `requires_action`, not an error |
| provider config | bad key, disabled account | fail, mark worker degraded |
| rate limited | provider quota | retry with backoff, respect `Retry-After` |

`ConnectorError::from_provider_response` maps Stripe-style `{ "error": { "code", "message",
"type" } }` bodies. Normalized codes are lowercase snake_case today; the control token error
code path uppercases to `CONNECTOR_ERROR`. The target is one uppercase machine code set.

### Retry and idempotency

- Task lease is 30 seconds. The worker posts a result once and logs a rejected result.
- Maximum task attempts is 3 by default. The orchestrator applies backoff.
- The provider key is the caller's `Idempotency-Key`, currently derived by the client. The
  target is `omni:{payment_intent_id}:{attempt_id}:{operation}`.
- There is no worker replay cache yet. A duplicate task delivery would call the provider
  again with the same idempotency key, which Stripe deduplicates. Other providers may not.
- A timeout with unknown outcome does not yet trigger a provider lookup. This is a gap.
- Refunds and captures must use a stable key per refund or capture operation.

### Health

Planned:

- Heartbeat body: worker id, connector, mode, manifest hash, active task count, last error
  code, prekey id, uptime.
- `degraded` after 30 seconds without a heartbeat; `offline` after 90 seconds.
- Routing excludes degraded and offline branches from new decisions. In-flight tasks continue.
- A worker with a provider config error marks itself degraded immediately.
- The schema already has `connector_health` for this data; no writer exists yet.

### Rotation

| Item | Interval | Procedure |
|---|---|---|
| Signed prekey | 7 days | publish new bundle, keep old private key for 24 hours |
| One-time prekeys | low-water 20 | replenish in batches of 100 |
| Identity key | 90 days | overlap, re-publish manifest, drain old sessions |
| Provider credential | 90 days or provider policy | add new key, verify, retire old after 24 hours |
| Manifest | on capability change | bump `manifest_version`, sign, routing refreshes |

None of these are automated today. Only initial prekey publication exists.

### Isolation

- One binary per connector: `connector-<name>` built from `app/connector/src/bin`. The
  provider set and the binary set are checked against `Registry::IDS`; the
  process boundary is what matters.
- Separate service account and network policy. Egress allowlist contains only the provider
  API and the control server.
- Read-only root filesystem, no shell, no package manager, no dynamic plugin loading.
- CPU and memory limits per process. A runaway connector must not starve others.
- Provider SDK version pinned in `Cargo.toml`; upgrades are a reviewed change.
- No connector crate is a dependency of `app/server` or `app/crates/api`.

## Alternatives

### One multi-connector worker process

Fewer deployments, shared HTTP pool. Rejected: a credential leak or provider crash takes down
every connector, and task namespaces blur.

### Connector plugins loaded into the server

Hyperswitch-style connector trait inside one binary. Rejected: server would hold credentials
and provider code, violating hard rules 1 and 3.

### Generic HTTP connector configured by JSON

Fast for simple gateways. Rejected for the core connectors: signing, 3DS, partial capture,
and webhook verification need code. It can be a later connector for trivial providers.

### Shared connector SDK crate with provider modules

Useful for common HTTP, retries, and error mapping. Allowed as a library, but each connector
still ships as its own binary and process. It must not become a monolith that links every
provider into one worker.

## Cross-cutting concerns

- **Blindness**: only ciphertext crosses the process boundary. Logs are allowlisted.
- **Idempotency**: provider key per operation; replay cache is planned.
- **Observability**: metrics by connector, operation, mode, and normalized code. No payload
  labels.
- **Compliance**: sandbox and live are separate deployments. Live credentials never appear
  in CI.
- **Deployment**: a connector release is independent of the server release. The manifest and
  contract hash gate compatibility once manifests are published.
- **Incident response**: revoke the provider key, drain the worker, replay failed tasks from
  the orchestrator.

## Rollout

1. Finish Stripe sandbox coverage: authorize, capture, void, refund, payout.
2. Add manifest publication, heartbeat, and durable replay cache.
3. Add unknown-outcome lookup.
4. Add rotation and health consumption in routing.
5. Replicate for Adyen and Checkout.com, then the matrix waves.

## Metrics

- Tasks claimed, completed, failed, retried per connector.
- Provider latency p50/p95 and error rate by normalized code.
- Idempotent replay hits.
- Unknown-outcome rate and lookup success rate.
- Heartbeat gaps and degraded minutes.
- Credential age and rotation lag.
- Manifest verification failures.
- Plaintext log findings; target zero.

## Open questions

1. Do we use official provider SDKs or direct HTTP? Stripe uses direct HTTP today.
2. Where does the worker replay cache live: the worker application DB or an embedded store?
3. Do we need a per-merchant worker process for providers with merchant-specific credentials,
   or can one worker hold a key map?
4. Which connector owns card vaulting before a dedicated vault exists?
5. How do we test live-only features without live credentials?
6. Is the manifest signed with the worker identity key or a separate manifest key?
7. Should `ConnectorSlot.task_type` be `stripe.authorize` instead of `connector.stripe`?
