#!/usr/bin/env bash
# Fetches the Temporal server checkout used as the architecture reference for the Rust engine.
# The checkout is reference-only: it is not built, not a cargo workspace member and not committed.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${ROOT}/third_party/temporal"
if [[ -d "${TARGET}/.git" ]]; then
    git -C "${TARGET}" fetch --depth 1 origin
    echo "temporal reference updated at $(git -C "${TARGET}" rev-parse --short HEAD)"
    exit 0
fi
git clone --depth 1 https://github.com/temporalio/temporal "${TARGET}"
echo "temporal reference cloned at $(git -C "${TARGET}" rev-parse --short HEAD)"
