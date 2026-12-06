# omni

C++ server (Bazel, GCC 16 + C++26 modules) with a copied Ghost frontend.

> **TIP — GCC 16 module header bug:** On a fresh Linux install you will very likely hit
> `error: no such file or directory: '.../include/c++/16/bits/std.cc'` on the first build.
> This is upstream GCC bug [libstdc++/119266](https://gcc.gnu.org/bugzilla/show_bug.cgi?id=119266)
> in `contrib/relpath.sh`: the generated `libstdc++.modules.json` resolves `bits/std.cc` one
> directory too shallow, because headers install under `/usr/include/c++/<ver>/` while the
> manifest lands under `/usr/lib/gcc/<target>/<ver>/`. It is not a build-system bug.
> Run `scripts/fix-gcc16-modules.sh` once after installing GCC 16 (and again after a GCC
> major-version bump) to add the symlink that makes the manifest's path resolve correctly,
> without modifying any package-managed file.

## Layout

- `include/`, `plugins/` — C++ modules and their concrete plugin backends.
- `deploy/` — container definitions and runtime configuration.
- `visual/` — frontend copied from the Ghost monorepo (`apps/`, `koenig/`, `packages/`,
  `contracts/`). UI only; no request construction or domain rules.

## Request flow

```
visual (TypeScript) -> C++ server
```

## Common commands

```sh
scripts/fix-gcc16-modules.sh  # one-time GCC 16 libstdc++ module symlink fix
make build
make test
make visual-install && make visual-dev
```
