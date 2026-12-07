# 0003 — Blind routing

Status: in progress. `app/crates/routing-engine` and `app/routing-worker` are implemented.
`ConnectorEnvelope` and signed `ControlToken` activation exist. Fallback is computed by the
engine but is not wired into the DAG yet.

## Objective

Let a routing worker choose the connector while the server learns only ciphertext, connector
task names, branch indexes, sizes, and timings. The server executes a signed branch; it never
evaluates a rule or reads an amount.

## Background

Hyperswitch routing runs on the server because the server already sees payment data. In this
system the server must not. Routing needs amount, currency, country, payment method, merchant
profile, connector health, and cost. Those inputs travel encrypted from the client to the
routing worker.

Two constraints shape the design:

1. The routing worker must not receive the full payment payload. It sees routing metadata
   only, so a routing-worker compromise does not expose card data.
2. The server must not choose the connector. It may only activate the branch the routing
   worker signed.

## Goals

1. Define the sealed routing envelope and the routing context.
2. Define the rule inputs, weighted split, and fallback order.
3. Make every server-visible field explicit in a leakage table.
4. Keep routing rules and scores inside the routing worker.
5. Support rule-set versioning, canary, and rollback without redeploying the server.

## Non-goals

- Client-side final routing. The client supplies metadata; the worker decides.
- Server-side rule evaluation, even on encrypted data.
- A machine-learned routing model in this phase. Rules and weighted splits only.
- Cross-merchant learning without an explicit data-sharing agreement.
- Hiding traffic volume, connector choice, or timing from the server. These are accepted
  leaks; see the table.
- A central routing HTTP endpoint. Routing is a DAG task (`route.decide`), not a public API.

## Design

### Actors

| Actor | Holds | Sees |
|---|---|---|
| Merchant client SDK | PAN, amount, currency, customer data, routing metadata | everything it sends |
| Server (`app/server`) | control DB, task result signing key | ciphertext, ids, task types, branch, sizes, timings |
| Routing worker (`app/routing-worker`) | rule set, routing private keys | routing metadata in plaintext |
| Connector worker (`plugins/connector/<name>`) | provider credentials, its private keys | payment payload for its branch |

### Envelope

The client builds a `ConnectorEnvelope` in `crates/contracts/src/connector_envelope.rs`:

```rust
pub struct ConnectorEnvelope {
    routing_ciphertext: String,
    routing_key_id: String,
    connectors: BTreeMap<String, String>,
}
```

- `routing_ciphertext` is a Signal `PreKeyMessage` sealed to the routing worker. Its plaintext
  is a `RoutingContext`.
- `connectors` maps connector id to a separate `PreKeyMessage` sealed to that connector
  worker. The client seals the payment payload once per candidate connector.
- The envelope is serialized and stored as the task input ciphertext. The server treats it as
  one opaque string.
- `ConnectorEnvelope::validate` rejects empty routing messages, empty connector maps, and
  empty per-connector messages.

The routing worker never opens the per-connector messages. It only checks that the selected
connector has one.

### Routing context

`app/crates/routing-engine/src/routing_context.rs`:

| Field | Type | Use |
|---|---|---|
| `merchant_id` | string | merchant policy |
| `amount_minor` | i64 | amount range rules |
| `currency` | string | currency support |
| `method` | string | card, bank_transfer, wallet, pay_later |
| `country` | optional string | regional rules |
| `network` | optional string | card network |
| `issuer_bin_prefix` | optional string | issuer rules |

All fields are plaintext only inside the routing worker. They are never logged with values and
never returned to the server.

### Flow

1. The client fetches the routing worker and candidate connector prekey bundles from the key
   directory (`GET /v1/keys/{key_id}`).
2. The client seals `RoutingContext` to the routing worker and the payment payload to each
   candidate connector. It submits the resulting `ConnectorEnvelope` with the payment create
   request and an `Idempotency-Key`.
3. The server stores the envelope as `payload_ciphertext` and starts the payment workflow.
   The first node is `TASK route.decide`.
4. The routing worker claims `route.decide`, decrypts the routing message, parses
   `RoutingContext`, evaluates the local rule set, and selects a `ConnectorSlot`.
5. It signs a `ControlToken { branch_id }` and returns a placeholder encrypted result.
6. The orchestrator verifies the token and activates the DAG branch whose `branch_index`
   matches `branch_id`. That branch creates `stripe.authorize`, `adyen.authorize`, or the
   selected connector task.
7. The connector worker claims its task, decrypts its own envelope entry, calls the provider,
   encrypts the result to `result_key_id`, and signs the result webhook.

### Sequence

```
Merchant SDK          Server                Routing worker        Connector worker
    |                    |                        |                     |
    |-- GET /v1/keys --->|                        |                     |
    |<-- prekey bundles -|                        |                     |
    |                    |                        |                     |
    |== seal routing context to routing key ==    |                     |
    |== seal payload to each connector key ==     |                     |
    |-- POST /v1/payments (ConnectorEnvelope) --->|                     |
    |                    |-- store payload_ciphertext                   |
    |                    |-- create TASK route.decide ----------------->|
    |                    |                        |-- claim            |
    |                    |                        |-- decrypt context  |
    |                    |                        |-- evaluate rules   |
    |                    |<-- ControlToken{branch_id} + {} ciphertext --|
    |                    |-- verify token         |                     |
    |                    |-- SWITCH branch_id     |                     |
    |                    |-- TASK stripe.authorize --------------------->|
    |                    |                        |      claim, decrypt |
    |                    |                        |      call provider  |
    |                    |<-- signed result + ciphertext ----------------|
    |                    |-- verify signature     |                     |
    |                    |-- JOIN / TERMINATE     |                     |
    |<-- status -----------------------------------|                     |
```

### Rule model

`RoutingCondition` variants in `app/crates/routing-engine/src/routing_condition.rs`:

| Condition | Matches | Required capability tags |
|---|---|---|
| `AmountRange { min, max }` | amount in inclusive minor-unit range | none |
| `CurrencyIn([..])` | ISO 4217 currency | `currency:<CODE>` |
| `MethodIn([..])` | payment method | `method:<name>` |
| `CountryIn([..])` | ISO 3166 country | `country:<CODE>` |
| `IssuerBinPrefix(prefix)` | BIN prefix | `bin:<prefix>` |
| `Always` | every context | none |

`RoutingRule` has `id`, `name`, `priority`, `enabled`, `condition`, `split`, and `fallback`.
Rules are sorted by descending priority; duplicate ids and priorities are rejected. The first
matching enabled rule with an eligible slot wins.

`SplitWeight` is a connector id plus a weight. The selection hashes the caller's task id (or
idempotency key) so a retried task selects the same connector without server state. The
wildcard `*` resolves to the first eligible slot.

`ConnectorSlot` is derived from the rule file by
`app/routing-worker/src/slot_registry.rs`: every named connector in a split or fallback
becomes a slot, in first-reference order, with the capability tags its rules require. The
slot's `task_type` is currently `connector.<id>` as metadata; the actual worker task is
`<id>.<operation>`. This mismatch is an open question.

Example rule file (`app/routing-worker/routing-rules.json`):

```json
[
  {
    "id": "stripe-preferred",
    "priority": 10,
    "enabled": true,
    "condition": { "kind": "method_in", "value": ["card"] },
    "split": [
      { "connector_id": "stripe", "weight": 80 },
      { "connector_id": "adyen", "weight": 20 }
    ],
    "fallback": ["adyen"]
  }
]
```

Rules load from a worker-local file (`APP_ROUTING_RULES`, default `routing-rules.json`). A
missing file uses `DefaultRules`; a malformed file is an error.

### Fallback

The engine computes `RoutingDecision.fallback`, an ordered list of connector ids. The current
worker signs only the selected `branch_id`; the fallback list does not cross the control
plane. Therefore fallback is not yet an executable DAG chain.

Target behavior:

- The routing worker returns a signed branch plan or a compact signed list of branch ids.
- The server builds a chain of `SWITCH` edges in the same order.
- Only normalized retryable error codes advance the chain. A decline does not.
- A `FORK` is never used for fallback. Parallel branches could charge twice.
- `branch_count` is capped at 8.

Until that lands, a connector failure returns `CONNECTOR_ERROR` and the payment fails. This is
a known gap, not an implemented fallback.

### Control token

`crates/contracts/src/control_token.rs`:

```rust
pub struct ControlToken {
    pub branch_id: Option<u32>,
    pub branch_count: Option<u32>,
    pub continue_loop: Option<bool>,
    pub error_code: Option<String>,
    pub mac: String,
}
```

- The routing worker signs with the deployment HMAC secret through
  `orchestrator::ControlTokenVerifier`.
- The server verifies the MAC before activating a branch.
- `branch_id` must be less than `branch_count` when `branch_count` is set.
- The token is not bound to the envelope hash today. A token from another task could be
  replayed if the server accepted it. Target: bind the token to task id and envelope hash.
- There is no Ed25519 `RoutePlan` and no `plan_hash` in the current code.

### Leakage table

| Data | Server sees | Routing worker sees | Connector worker sees |
|---|---|---|---|
| payment intent id | yes | no | no |
| merchant account id | yes | yes | no |
| API key id | yes | no | no |
| idempotency key | yes | task id only | no |
| status and attempt count | yes | no | no |
| connector task type | yes | connector id | own task |
| envelope connector map keys | yes, plaintext JSON keys | yes | own key |
| branch index | yes | yes | no |
| branch count | yes, from DAG definition | yes | no |
| ciphertext byte size | yes | routing only | own payload |
| timings | yes | yes | yes |
| retryable error code | yes | no | yes |
| amount | no | yes | yes |
| currency | no | yes | yes |
| country | no | yes | yes |
| payment method type | no | yes | yes |
| card BIN, issuer | no | BIN prefix, network | full payload |
| PAN, expiry, CVV | no | no | yes, if the connector needs it |
| cardholder name, address | no | no | yes |
| customer email or phone | no | no | yes |
| provider credentials | no | no | yes |
| routing rule body | no | yes | no |
| routing score and cost | no | yes | no |
| provider request or response | no | no | yes |
| 3DS challenge content | no | no | yes |
| refund reason | no | no | yes |
| dispute evidence | no | no | yes |
| webhook payload | no | no | ciphertext |

The envelope map keys expose which connectors the client prepared. That is an accepted leak,
but it also means the server can see candidate connector names before the decision. Target:
replace keys with opaque branch ids or hash them, and keep the mapping inside the client and
routing worker.

Traffic analysis remains possible: the server sees merchant activity, frequency, branch, and
rough payload size. Fixed-size padding narrows the size leak but does not remove it.

### Threat model

In scope:

- Compromised server process, control database read, backup theft, log exfiltration.
- Malicious operator with server access but no worker access.
- Replay of a control token.

Out of scope:

- Compromised client device or merchant backend. They hold plaintext by definition.
- Compromised connector worker. It holds provider credentials and one branch payload.
- Compromised routing worker. It holds routing metadata and rule sets, not card data.
- Global traffic analysis by a network observer. Use TLS and padding; accept residual risk.

### Key management

- Routing worker publishes identity, signed prekey, and one-time prekeys at boot through
  `POST /v1/keys/{key_id}`.
- Signed prekey rotation and one-time prekey replenishment are planned, not automated.
- The control token HMAC secret is deployment-wide today. Target: per-worker secret with
  overlap rotation.
- Server config contains public keys only.

## Alternatives

### Two-phase plan endpoint

`POST /v1/routing/plan` returns a full plan, then the client submits envelopes. Attractive
for exposing fallback before payment creation, but it adds a round trip and a second
idempotency surface. Rejected for the current DAG-task design. Revisit when fallback is wired.

### Server-side routing

Hyperswitch-style. Rejected: requires plaintext amount, currency, and method on the server.
Violates hard rule 1.

### Client-side routing

The client picks the connector and sends one envelope. Rejected: every merchant needs the
full rule set and health feed, leakage of strategy is worse, and there is no central
fallback authority.

### Encrypted rules evaluated by the server

Use order-preserving encryption, secure aggregation, or a TEE. Rejected for v1: complexity
and a new trust assumption. A TEE routing worker is a possible later variant.

### Routing hints, server chooses

Client sends a ranked list; server picks. Rejected: the server still makes the decision and
can be induced to pick a different branch.

## Cross-cutting concerns

- **Replay**: a token is not yet bound to task id or envelope hash. Add binding before live
  traffic.
- **Idempotency**: weighted splits hash the task id, so a retried task selects the same
  connector.
- **Health**: `connector_health` exists in the schema, but the routing worker does not consume
  it yet. It uses the rule file only.
- **Audit**: the server stores the signed token with the task. It can prove which branch it
  executed without reading the context.
- **Rate limits**: routing is internal; there is no public plan endpoint to probe.
- **Failure**: if the routing worker is unavailable, the payment workflow stalls. It does not
  fall back to a default connector.
- **Privacy**: reason codes stay local; only the branch id crosses. The connector id is
  implied by the DAG branch, not carried in the token.

## Rollout

1. Bind `ControlToken` to task id and envelope hash.
2. Return the fallback list in a signed form and build the `SWITCH` chain.
3. Consume `connector_health` instead of static rules only.
4. Add rule-set versioning and signed rule files.
5. Add the routing fallback end-to-end gate from [0008](0008-delivery-plan.md).
6. Replace plaintext connector map keys with opaque branch ids.

## Metrics

- `route.decide` latency p50/p95.
- Decision failures by machine code.
- Branch distribution per merchant.
- Fallback rate and fallback success rate; currently not measurable because fallback is not
  wired.
- Token verification failures; target zero outside tests.
- Routing worker availability.

## Open questions

1. Does `ConnectorSlot.task_type` become `<id>.authorize`, or stay metadata while the DAG
   names the task?
2. How does the routing worker return a fallback chain without leaking connector ids to the
   server beyond the DAG branch names?
3. Should the token carry `branch_count` and a plan hash, or a new `RouteToken`?
4. How many fallback branches are useful before latency outweighs recovery? Start with 3,
   cap at 8.
5. Should health come from `connector_health` rows, heartbeats, or both?
6. How do we prove a branch was excluded for health, not margin, to a merchant?
7. Do envelope connector keys need to be opaque now, or after the first multi-connector
   deployment?
