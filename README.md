# Blind payments platform

Rust workspace for a Hyperswitch-style payments orchestrator with end-to-end encryption.
The server is blind: it stores ciphertext, routing metadata and workflow state only. It never
holds a private key and never decrypts a payment.

## Layout

```
app/          application layer and runnable binaries
  server worker client payment-client routing-worker webhook-dispatcher analytics-worker
  crates/{payments,routing-engine,api,models}
  connector/  one package: src/core, src/runtime, src/providers/<18>, src/bin/connector-*
crates/       core libraries
  contracts schema entities migrations database durable orchestrator outbox webhooks
  routing transport generators rules relay crypto signal interfaces utils ...
plugins/      every generator/backend plugin in one place
  connector/  (removed: every connector now builds from app/connector)
  generator-rest db-postgres cache-redis storage-s3 sample-tasks
third_party/  temporal/ reference checkout for the durable engine (git-ignored)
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
- PostgreSQL access goes through SeaORM entities; migrations stay hand-written SQL and remain the
  source of truth. Configuration layers through `figment`: defaults, then `APP_CONFIG`, then `APP_*`.
- Execution durability follows Temporal's model in Rust (`crates/durable`): an append-only
  `execution_events` history plus deterministic replay. The Go server is reference only.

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
  the hand-wired paths (`messages`, `workflows`, `refunds`, `mandates`, `payouts`)

CI must fail on drift: `cargo xtask generate && git diff --exit-code`.

## Design docs

- `docs/design/rust/` — workspace, transport, encryption, orchestrator, cutover
- `docs/design/payments/` — parity scope, generated models, blind routing, connector
  workers, lifecycle, webhooks, connector matrix, delivery plan, connector consolidation,
  durable execution
