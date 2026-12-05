# visual

Frontend copied from the Ghost monorepo. Contains only `apps/`, `koenig/`, `packages/`,
`contracts/` and the root pnpm configuration — the Ghost `ghost/` backend and `e2e/` are
deliberately absent.

Do not add request logic here. Call the SDK through
`packages/congelado-sdk/src/index.ts`, which wraps the prebuilt WASM glue in
`packages/congelado-sdk/pkg`.

```sh
pnpm install
pnpm dev
```
