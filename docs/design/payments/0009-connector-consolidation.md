# 0009 — Connector consolidation

Status: implemented. All eighteen providers live in one crate: 271 files and ~35,000 LOC became
81 files and 15,407 LOC, 28 packages became 1, and `plugins/connector` no longer exists. Verified by
`cargo test --workspace`, clippy, style, and the payments e2e running `connector-stripe` from the
consolidated crate.

## Objective

Collapse the connector packages into one crate that emits one worker binary per connector, so
the duplicated worker runtime is written once and provider differences are reduced to a declared
manifest, a credential list and request/response shaping.

## Background

Before this change every connector shipped two packages: a client under
`app/connector/<provider>` and a worker under `plugins/connector/<provider>`. The worker package
was a copy of the same twelve modules in all fourteen connectors, differing only in the provider
type name, the credential field list and the task verbs.

Measured on the tree that includes the Apple Pay, Google Pay, ACH and SEPA rail crates:

| Metric | Current | After |
| --- | --- | --- |
| Packages | 28 | 1 |
| Rust files | 271 | 81 |
| Rust LOC | ~35,000 | 15,407 |
| `Cargo.toml` files | 28 | 1 |
| Workspace member and dependency entries | 54 | 2 |

Raw checksum evidence for the worker modules:

```
result_mapper:      14 copies, 1 unique hash   (byte-identical)
task_failure:       14 copies, 1 unique hash   (byte-identical)
worker_identity:    14 copies, 14 hashes       (differ only by the provider name)
session_responder:  14 copies, 14 hashes       (differ only by the provider name)
result_encryptor:   14 copies, 14 hashes       (Square adds one test)
worker.rs:          14 copies, 14 hashes       (minimum similarity 0.99)
```

Across the twelve repeated modules that is 17,631 LOC of scaffolding, of which 16,372 LOC (93%)
disappears when kept once. The settings layer adds 42 files and 3,767 LOC that collapse into one
loader plus roughly fifteen declaration lines per provider.

The provider layer is not duplicated. Credentials, environment variables, auth headers,
endpoints, amount exponents and error envelopes all differ; only the request skeleton repeats.

## Goals

1. One workspace package for every connector.
2. One generic worker runtime parameterized by a provider type.
3. One binary per connector, preserving one process and one task namespace per connector.
4. Credentials, environment names and manifest data declared in one place per provider.
5. Provider tests preserved as the regression oracle for request shaping.

## Non-goals

1. Unifying provider request bodies through configuration.
2. Sharing one binary across connectors selected by environment variable.
3. Changing the connector trait or the envelope wire format.

## Design

```
app/connector/            package = "connectors"
  src/core/               existing sdk types, moved verbatim
  src/provider.rs         Provider trait: ID, OPERATIONS, CURRENCIES, CREDENTIALS, build()
  src/manifest.rs         Operation enum and manifest assembly from provider constants
  src/runtime/            worker loop, context, settings, identity, session, encryptor,
                          mapper, failure, dispatcher
  src/providers/<p>/      request and response shaping only
  src/bin/connector-<p>.rs
```

Each binary is five lines and names its provider:

```rust
#[tokio::main]
async fn main() {
    std::process::exit(connectors::runtime::run::<connectors::providers::adyen::Adyen>().await);
}
```

Task namespaces stay compile-time because `OPERATIONS` is an associated constant of the provider
type. A binary that references one provider cannot claim another provider's verbs, so the
process and namespace isolation in [0004](0004-connector-workers.md) becomes structural rather
than conventional. Binary names do not change, so deployment paths and `tests/payments_e2e.sh`
continue to work.

Parameterization splits three ways, each where it costs nothing:

1. Associated constants for manifest and credential data, so nothing is looked up at runtime.
2. Generics at the worker boundary, so the loop is monomorphized once per binary.
3. `Arc<dyn Connector>` for operation dispatch, which already exists in the current dispatcher.

### Credentials

Each provider declares its fields once:

```rust
const CREDENTIALS: &[CredentialField] = &[
    CredentialField::secret("api_key", &["ADYEN_API_KEY", "ADYEN_SECRET_KEY"]).required(),
    CredentialField::plain("base_url", &["ADYEN_BASE_URL"]).default(DEFAULT_BASE_URL),
    CredentialField::flag("sandbox", &["ADYEN_SANDBOX"]).default("true"),
];
```

A single loader merges the `APP_CONFIG` table with the environment, parses the accepted boolean
forms, validates required fields, and returns credentials whose `Debug` output is redacted. Error
strings reproduce the current wording, so existing assertions on messages keep holding.

## Alternatives

1. **One binary selected by `CONNECTOR_ID`.** Rejected: the artifact then contains every
   provider and the namespace guarantee depends on discipline instead of construction.
2. **A macro that expands a full worker per provider.** Rejected: it reproduces the same
   scaffolding at build time and moves the duplication rather than removing it.
3. **Generated `src/bin` files from a table.** Rejected as a runtime mechanism; a verification
   task that asserts the binary set matches the provider registry covers the drift risk with less
   machinery.
4. **Feature flags per provider.** Deferred until release binaries are measured; default features
   keep every provider compiled so `cargo test -p connectors` stays complete.

## Cross-cutting concerns

1. **Blindness.** Connector crates are not dependencies of `server`, `api`, `payments` or the
   payment client. The payments crate stores `connector_id` as an opaque string. Merging cannot
   move provider code or plaintext toward the server.
2. **Test isolation.** Fourteen test binaries become one, so tests must not mutate the process
   environment. Settings resolve through a `SettingsSource` trait with an injected implementation.
3. **Build cost.** One library compiled once plus trivial links replaces fourteen libraries and
   fourteen worker packages.

## Rollout

1. Baseline the workspace and capture the provider request assertions as the oracle.
2. Create the crate, move the sdk into `core`, and keep the tree green with path changes only.
3. Port one worker (`adyen`) into `runtime`, delete the corresponding worker package, and verify
   that the binary publishes its prekey bundle, claims only `adyen.*` and rejects `stripe.*`.
4. Migrate the remaining providers in batches of three or four, deleting both packages per
   provider and adding one binary.
5. Move Stripe out of the sdk into `providers/stripe` and re-point the payments e2e build.
6. Collapse the settings files, remove the workspace member and dependency entries, and update
   [0007](0007-connector-matrix.md).
7. Add a check that the binary set equals the provider registry and that every provider manifest
   validates.

Estimated effort: half a day for the crate, runtime and pilot; two days for the mechanical
migration; half a day for settings and cleanup.

## Metrics

1. Rust files and LOC per connector package.
2. Build wall-clock for `cargo test -p connectors`.
3. Release binary size per connector.
4. Test count retained from the provider layer.

## Open questions

1. Whether the merged package is named `connectors` (proposed) or keeps `connector`.
2. Whether released binaries need per-provider features once size is measured.
