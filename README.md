# Blind payments platform

Rust workspace for a Hyperswitch-style payments orchestrator with end-to-end encryption.
The server is blind: it stores ciphertext, routing metadata and workflow state only. It never
holds a private key and never decrypts a payment.

## Layout

```
app/          application layer and runnable binaries
  server worker client payment-client routing-worker
  crates/{payments,routing-engine,api}
  connector/sdk + connector/{adyen,checkout,paypal,braintree,square}
crates/       core libraries
  contracts schema entities migrations database orchestrator outbox webhooks
  routing transport generators rules relay crypto signal interfaces ...
plugins/      every plugin in one place
  connector/{stripe,adyen,checkout,paypal,braintree,square}
  generator-rest db-postgres cache-redis storage-s3 sample-tasks
docs/         design docs (docs/design/rust, docs/design/payments)
```

- `crates/generators` and the rest of the generic core have no knowledge of payments.
- `app/` owns the payments domain, routing, connector SDK, API and every binary.
- Every database model is generated: SQL migrations → `MigrationIntrospector` →
  `generator-entities`/`generator-rest`.
- Every connector is a worker process built from `app/connector` (package `connectors`):
  one provider module plus one `connector-<provider>` binary per connector.
- Routing is decided by a routing worker (`route.decide`) and returned as a signed branch
  token; the server only dispatches.

## Commands

```sh
cargo fmt --all --check
cargo xtask check-style crates app plugins
cargo test --workspace
cargo xtask generate

export APP_DATABASE_URL='postgres://postgres@127.0.0.1:5432/omni?sslmode=disable'
make smoke          # server + 2 workers + 2 clients (encrypted echo)
make payments-e2e   # routing worker + Stripe worker + payment client + mock Stripe
./scripts/rust-ci.sh
```

## Generated artifacts

- `app/crates/models/src/*` — sqlx row structs, `@generated`
- `app/crates/api/src/generated/*` — REST route table, OpenAPI 3.1, worker client, DTOs,
  table metadata
- generated CRUD: list/get/create/patch/delete mounted for every generated table except
  the hand-wired control/payments paths (`messages`, `workflows`, `refunds`)

CI must fail on drift: `cargo xtask generate && git diff --exit-code`.

## Design docs

- `docs/design/rust/` — workspace, transport, encryption, orchestrator, cutover
- `docs/design/payments/` — parity scope, generated models, blind routing, connector
  workers, lifecycle, webhooks, connector matrix, delivery plan
