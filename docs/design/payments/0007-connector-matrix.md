# 0007 — Connector matrix

Status: implemented for 14 connector workers. Wallets and bank rails are capabilities of those connectors, not separate workers. Stripe, Adyen, Checkout.com, PayPal, Braintree, Square,
Mollie, Klarna, Authorize.net, Nuvei, Worldpay, Rapyd, Shift4 and Affirm each have a connector
client, a worker process under `plugins/connector/<provider>`, and unit-tested request/response
shaping against a fake transport. Live sandbox certification is still pending.

## Objective

One table that answers: which connector, which capabilities, which currencies and regions,
which delivery wave, and which task namespace. Each row is the contract for one worker
process.

## Background

[0001](0001-parity-and-scope.md) lists the target provider families. [0004](0004-connector-workers.md)
defines the worker contract. This document turns the list into rows with status and
capability flags so routing, delivery, and testing can be planned without reading provider
docs.

## Goals

1. Enumerate every targeted connector and rail.
2. Record capabilities that routing and lifecycle need.
3. Assign a wave and a status per row.
4. Enforce one row, one process, one task namespace.
5. Give each row a manifest and a sandbox test suite as its definition of done.

## Non-goals

- Exhaustive provider feature parity. The manifest is authoritative per build; this table is
  the planning view.
- Exact currency counts. Provider currency sets change; the manifest carries the live list.
- Pricing or commercial terms.
- Certification status with card networks or providers.
- Connectors that are only reachable through another row. If Stripe provides Klarna, that is
  a Stripe capability, not a separate Klarna row, unless we integrate Klarna directly.

## Design

### Capability legend

| Code | Capability |
|---|---|
| C | Cards, including credit and debit |
| W | Wallets, including Apple Pay and Google Pay |
| B | Bank transfer, ACH, SEPA, Faster Payments, PAD |
| BNPL | Buy now, pay later |
| P | Payouts |
| R | Refunds, full and partial |
| PC | Partial capture and multiple captures |
| 3DS | 3-D Secure or provider equivalent |
| M | Mandates and stored credentials |
| WH | Signed provider webhooks |

`yes` means the connector build must support it. `partial` means provider or market limits
apply and the manifest must encode them. `no` means the row does not claim it.

### Connector rows

Currencies are representative. The manifest is the live list.

| Connector | Namespace | Wave | Methods | Currencies | Regions | Status |
|---|---|---|---|---|---|---|
| Stripe | `stripe.` | 1 | C, W partial | USD, EUR, GBP, CAD, AUD, CHF, SEK, NOK, DKK, JPY, SGD, HKD, NZD | US, GB, DE, FR, NL, IE, ES, IT, CA, AU, NZ, SG, HK, JP | implemented (worker) |
| Adyen | `adyen.` | 1 | C | USD, EUR, GBP | US, GB, DE, FR, NL | implemented (worker) |
| Checkout.com | `checkout.` | 1 | C, W, B | USD, EUR, GBP plus local | Global | implemented (worker) |
| Braintree | `braintree.` | 2 | C, W, B | USD, EUR, GBP, AUD, CAD | Global | implemented (worker) |
| PayPal | `paypal.` | 2 | W, C | USD, EUR, GBP, CAD, AUD, JPY, SGD, HKD, MXN, BRL, CHF, SEK, NOK, DKK, NZD | US, GB, DE, FR, NL, IE, ES, IT, CA, AU, NZ, SG, HK, JP, MX, BR | implemented (worker) |
| Square | `square.` | 2 | C, W | USD, CAD, GBP, AUD, JPY, EUR, NZD, SGD, HKD, CHF, SEK, NOK, DKK | US, CA, GB, AU, JP, IE, FR, ES, NZ, SG, HK | implemented (worker) |
| Worldpay | `worldpay.` | 3 | C, W, B | USD, EUR, GBP plus local | Global | implemented (worker) |
| Authorize.net | `authorize-net.` | 3 | C, B | USD, CAD, GBP, EUR | US, CA, UK, EU | implemented (worker) |
| Nuvei | `nuvei.` | 3 | C, W, B | USD, EUR, GBP plus local | Global | implemented (worker) |
| Rapyd | `rapyd.` | 3 | C, W, B | USD, EUR, GBP plus local | Global | implemented (worker) |
| Shift4 | `shift4.` | 3 | C, W | USD, CAD, GBP, EUR | US, CA, UK, EU | implemented (worker) |
| Mollie | `mollie.` | 3 | C, W, B, BNPL | EUR, GBP, USD, CHF, PLN | EU, UK | implemented (worker) |
| Klarna | `klarna.` | 3 | BNPL | EUR, GBP, USD, SEK, NOK, DKK, PLN | EU, UK, US, AU | implemented (worker) |
| Affirm | `affirm.` | 3 | BNPL | USD, CAD | US, CA | implemented (worker) |
| Apple Pay | `applepay.` | 2 | W | Provider-declared | Global where available | capability of card connectors |
| Google Pay | `googlepay.` | 2 | W | Provider-declared | Global where available | capability of card connectors |
| ACH | `ach.` | 3 | B | USD | US | capability of bank-rail connectors |
| SEPA | `sepa.` | 3 | B | EUR | SEPA zone | capability of bank-rail connectors |
| Faster Payments | `fps.` | 4 | B | GBP | UK | planned |
| PAD | `pad.` | 4 | B | CAD | CA | planned |
| Crypto on/off-ramp | `crypto.` | deferred | - | Provider-declared | Licensed jurisdictions | deferred |

Notes:

- Apple Pay and Google Pay are wallet processes that validate the wallet token and return a
  network token. They do not call a card connector themselves. The orchestrator then
  dispatches the card connector chosen by routing.
- ACH, SEPA, Faster Payments, and PAD are direct bank-rail workers. The same methods can also
  be capabilities of Stripe, Adyen, or Checkout.com. If a merchant uses the card connector's
  bank capability, no separate rail row is used.
- Crypto has no namespace implementation and no compliance approval. It stays deferred.

### Capability matrix

| Connector | C | W | B | BNPL | P | R | PC | 3DS | M | WH |
|---|---|---|---|---|---|---|---|---|---|---|
| Stripe | yes | partial | no | no | yes | yes | yes | partial | no | no |
| Adyen | yes | no | no | no | yes | yes | yes | no | no | no |
| Checkout.com | yes | yes | yes | partial | yes | yes | yes | yes | yes | yes |
| Braintree | yes | yes | partial | no | partial | yes | yes | yes | yes | yes |
| PayPal | yes | yes | no | no | yes | yes | partial | yes | yes | yes |
| Square | yes | partial | no | no | no | yes | yes | yes | partial | yes |
| Worldpay | yes | yes | yes | partial | yes | yes | yes | yes | yes | yes |
| Authorize.net | yes | no | partial | no | no | yes | yes | yes | partial | yes |
| Nuvei | yes | yes | yes | partial | yes | yes | yes | yes | yes | yes |
| Rapyd | yes | yes | yes | partial | yes | yes | partial | yes | partial | yes |
| Shift4 | yes | yes | no | no | partial | yes | yes | yes | partial | yes |
| Mollie | yes | yes | yes | yes | yes | yes | partial | yes | yes | yes |
| Klarna | partial | no | no | yes | no | yes | partial | yes | partial | yes |
| Affirm | partial | no | no | yes | no | yes | partial | no | partial | yes |
| Apple Pay | no | yes | no | no | no | no | no | yes | no | no |
| Google Pay | no | yes | no | no | no | no | no | yes | no | no |
| ACH | no | no | yes | no | no | partial | no | no | yes | yes |
| SEPA | no | no | yes | no | no | partial | no | no | yes | yes |
| Faster Payments | no | no | yes | no | no | partial | no | no | yes | yes |
| PAD | no | no | yes | no | no | partial | no | no | yes | yes |

### Status per phase

| Phase | Rows | Current status | Gate |
|---|---|---|---|
| 1 | Stripe, Adyen, Checkout.com | worker + client, sandbox pending | Authorize, capture, refund, webhook verify in sandbox |
| 2 | Braintree, PayPal, Square, Apple Pay, Google Pay | Braintree/PayPal/Square worker + client, sandbox pending; wallets planned | Wallet flow plus PayPal and Square sandbox |
| 3 | Worldpay, Authorize.net, Nuvei, Rapyd, Shift4, Mollie, Klarna, Affirm, ACH, SEPA | planned | Each row's sandbox suite |
| 4 | Faster Payments, PAD | planned | Bank-rail sandbox or provider simulator |
| deferred | Crypto on/off-ramp | deferred | Compliance and partner review |

Status values per row: `planned`, `in progress`, `sandbox`, `live`, `deferred`. A row moves
to `in progress` when its worker skeleton, manifest, and first operation test exist. Stripe
meets the skeleton and manifest bar; it has no sandbox suite yet. A row moves to `sandbox`
when all listed capabilities pass against the provider sandbox. It moves to `live` after
live credentials, a canary merchant, and the blindness gate pass.

### The namespace rule

Each row maps to exactly one worker task-type namespace:

- One row, one process: `plugins/connector/<key>`, `plugins/connector/<key>`, or
  `plugins/connector/<key>` (Stripe today). The layout is being consolidated; the rule is one
  binary per row.
- One process, one prefix: `<key>.`, for example `stripe.`.
- One prefix, a closed verb set: `authorize`, `capture`, `void`, `refund`, `payout`,
  `mandate`, `webhook`, `sync`.
- No connector may claim another connector's prefix.
- No wildcard claims. A worker lists exact task types.
- Wallet and rail rows follow the same rule: `applepay.tokenize`, `ach.debit`, `sepa.debit`.
- A provider capability reached through another connector does not get a prefix.

Adding a row requires:

1. A manifest with capabilities, currencies, countries, methods, and modes.
2. A worker binary and a task namespace.
3. A sandbox test suite covering authorize, capture, refund, and webhook verification where
   applicable.
4. A matrix update with status and wave.
5. A routing rule-set test that can select the row.

## Alternatives

### One row per provider feature

Rejected: the matrix would explode and every feature would need a process. Capabilities are
flags on a row.

### One row per method

Rejected for the same reason. A connector's method set is a manifest field.

### Shared connector namespace

Rejected: routing could not map a task to one process, and a failed worker could claim
another connector's tasks.

### Multi-connector worker for related providers

Rejected: credential isolation and failure containment matter more than deployment count.

## Cross-cutting concerns

- **Routing**: the routing worker consumes the manifest and health feed. A row that is
  `planned` has no healthy worker and is never selected.
- **Testing**: each row owns a sandbox suite. CI runs the suites that have credentials; the
  rest run against recorded fixtures.
- **Credential isolation**: each row has its own secret set and its own service account.
- **Observability**: metrics are labeled by connector key, not by provider SDK name.
- **Release**: rows ship independently. The matrix status is updated in the same pull
  request that changes the worker.
- **Compliance**: regions in the table are planning guidance. The manifest and the provider
  contract are authoritative for a merchant.

## Rollout

1. Keep Stripe, Adyen, Checkout.com, PayPal, Braintree, and Square `in progress`; every
   other row `planned`.
2. Finish sandbox coverage for the six workers and move each to `sandbox`.
3. Add Worldpay, Authorize.net, Nuvei, Rapyd, Shift4, Mollie, Klarna, Affirm, and rails.
4. Add wallet rows after the card connectors can accept network tokens.
5. Add bank rails after the lifecycle supports asynchronous settlement.
6. Keep crypto deferred until a licensed partner and a compliance decision exist.

## Metrics

- Rows by status: planned, in progress, sandbox, live.
- Sandbox suite pass rate per row.
- Live authorization success rate per row.
- Fallback rate into and out of each row.
- Time from `in progress` to `sandbox` per row.
- Manifest drift between deployed worker and matrix.

## Open questions

1. Does Braintree's PayPal capability justify a separate row or only a flag?
2. Are Apple Pay and Google Pay workers, or flows inside each card connector? This table
   assumes workers; confirm before implementation.
3. Which bank rails get direct integrations versus connector capabilities?
4. Do we need a provider simulator for rows without a usable sandbox?
5. What is the minimum live canary for a new row?
6. Does Shift4 support marketplace payouts enough to claim `P`?
