# Rust workspace

Port of the C++ backend. Design docs live in `../docs/design/rust/`.

```sh
cargo xtask check-style crates apps plugins
cargo xtask generate
cargo test --workspace
../scripts/rust-ci.sh
```

Rules: one type per file, one inherent `impl` block, no free functions, builders as the
entry point. Generated files are `@generated` and exempt.

Lanes: `crates/interfaces` (ports), `contracts` (wire types), `crypto`/`signal`
(end-to-end encryption), `schema`/`entities`/`migrations`/`database` (storage),
`routing`/`transport` (hyper + pluggable backends), `orchestrator`/`relay`/`webhooks`/
`outbox`/`rules` (control plane), `generators`/`api` (generated REST), `apps/*`.

## Demo: server + workers + client

Requires PostgreSQL (`APP_DATABASE_URL`). No in-memory store exists.

```sh
export APP_DATABASE_URL='postgres://user:pass@127.0.0.1:5432/omni?sslmode=disable'
make rust-smoke
```

The smoke test starts one server and two workers, publishes their prekey bundles, runs two
clients that seal a task with X3DH + Double Ratchet, decrypts the worker result, and asserts
the control database contains ciphertext only.
