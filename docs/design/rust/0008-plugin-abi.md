# 0008 — Plugin ABI and generator plugins

Status: Partial (`generator-rest` implemented; host loader pending)

## Objective
Keep the C++ dynamic-plugin architecture in Rust so backends can ship as `.so` files.

## Design
Generator plugins export an `abi_stable` `RootModule` with a versioned prefix vtable. The
call surface is JSON only: `generate(graph_json, options_json) -> artifacts_json`, so no Rust
type layout crosses the boundary except `RString`. `plugins/generator-rest` exports
`GeneratorRestMod` and calls `generators::rest::RestGenerator`.

## Build requirements
- Host and plugin must use the same Rust toolchain (`rust-toolchain.toml`, 1.95.0).
- Plugin crates set `crate-type = ["cdylib", "rlib"]`.
- `abi_version` mismatch must refuse to load.

## Alternatives
- Plain C ABI: simpler, but every payload becomes manual FFI. Kept as fallback.
- Compile-time features only: rejected by product decision.

## Deferred
- Host-side loader and capability selection (`generators::GeneratorRegistry` exists).
- Cache, storage, mailbox and database plugins beyond the generator.
