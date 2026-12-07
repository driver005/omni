#!/usr/bin/env bash
# Rust workspace gate: formatting, style, lints, tests.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

cargo fmt --all --check
cargo xtask check-style crates apps plugins
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# End-to-end (skips itself when APP_DATABASE_URL is unset).
bash tests/smoke.sh
