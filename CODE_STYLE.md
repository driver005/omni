# Code style memory (this workspace)

Persistent summary of the user's preferred C++ style. Mirrors the rules appended to
`/home/default/dots/AGENTS.md` so they load every session.

## Construction / initialization (STRICT)

- **Always brace-initialize objects, never parentheses.**
  - Use `Cron{CronEngine::LOCAL}`.
  - Never `Cron(CronEngine::LOCAL)`.
  - Applies to every class construction, temporaries, members, and `make_unique` args
    where a choice exists: `Ttl{}.seconds(60)`, `ServiceKey{}.make<T>("x")`,
    `CronRuntime{CronEngine::LOCAL}`.
- Rationale: uniform init everywhere, avoids most-vexing-parse and narrowing surprises.

## Module architecture

- One C++20 module per subsystem: `base.cppm` primary interface (`export module core_x;`),
  partitions via `export module core_x:part;`.
- `base.cppm` re-exports public partitions; internal partitions re-exported only for
  toolchain correctness, with declarations in a non-exported namespace so consumers
  cannot name backend/driver types.
- Facade owns state via pImpl. Use `std::shared_ptr<detail::Runtime>` with an exported
  incomplete forward declaration so **all members can be defined inline** — no
  second namespace block, no out-of-line member definitions, no free helper functions.
- Builder is the only public entry point: `XBuilder` -> opaque `X` handle.

## Functions (STRICT)

- **No free functions.** Convert helpers to instance functors (class with `operator()`),
  e.g. `SqlTypeName{}`, `CompareValues{}`, `IsMiss{}`, `CacheEngineName{}`.
- **No static member functions.** Convert to non-static instance methods; call on a
  temporary where needed: `Ttl{}.seconds(60)`, `CronExpression{}.parse(expr)`,
  `SqlGenerator{}.select_columns<E>()`. Add a public default ctor to classes whose
  former static factories are now instance methods.
- Allowed exception: `operator|` / `operator&` on enums (no object to own them). Even
  these should be replaced with named methods (`combine()`, `intersects()`) if asked.
- No `consteval`/`static_assert` helper functions; compile-time metadata via ADL hooks
  emitted by macros (`CORE_DB_REFLECT`, `CORE_CACHE_ENTITY`, `CORE_CRON_JOB`).

## Files / tests

- One class (or one cohesive value type) and **one** `boost.ut` test suite per file.
- Tests live under `#ifdef CONGELADO_TEST` with `import boost.ut;` at the top.
- Each partition has its own `BUILD` using `congelado_module_library` with
  `base.cppm` as `primary_interface`.

## Reflection / queries

- **No `struct` in project C++ code.** Use `class` with private members, constructors,
  read-only accessors and fluent mutators. Exceptions: C ABI headers, system types,
  vendored third-party code, and standard-library specializations.
- Entity/job classes are classes with private state; a public static `field_metadata()`
  hook emits the reflection descriptors, and `static constexpr` member pointers are exposed
  only when external query helpers need them.
- Query builders are fluent and typed; member pointers validated with `static_assert`.

## Build

- Bazel only. No xmake, no conan.
- Online BCR deps in `MODULE.bazel`; `http_archive` only when no BCR module exists.
- `Makefile` wraps bazel: `make build`, `make dev`, `make test`, `make core`.
- External libs do the heavy lifting (hiredis/libpq for plugins), not hand-written
  platform code.

## Plugins

- Production backends live under `plugins/` and implement the relevant `interfaces::*`
  contract.
- Each plugin exposes the C vtable entrypoint:
  `extern "C" const CongeladoPluginVTable* congelado_plugin_entry(uint32_t host_abi_version)`.
- Host-side loading goes through `plugin_loader`; the legacy POCO `core_bridge` stack is gone.

## Additional rules (user, later session)

- **NO `::detail` namespaces anywhere.** Use plain namespaces (`core::x`) with
  non-exported declarations inside interface partitions, or separate internal
  partitions named without `detail`. Rename all existing `::detail` namespaces.
- **Core = abstractions/implementation only. Plugins = runners/concrete backends.**
  Production in-memory backends are gone; test-only reference backends live under
  `test/backends`. Core drivers accept injected interfaces or concrete test doubles.
- **Crypto lives in `core/crypto`.** AES-GCM, SHA-256, HMAC, sealed boxes, Ed25519,
  blind RSA, random bytes, hex and base64 belong there. Plugins keep only
  protocol-specific signing formats.
- **No redundant module-name prefixes in filenames.** In `include/core/<m>/`, files
  must not start with `<m>_`. Use `builder.cppm`, `runtime.cppm`, `query.cppm`,
  `hit.cppm`, `result.cppm`, `backend.cppm`, `status.cppm`, etc. Applies to
  `workflow_`, `search_`, `cache_`, `database_`, `cron_`, `auth_`, `bridge_`,
  `email_`, `storage_`, `settings_`, `theme_`, `activitypub_` and any other module.
