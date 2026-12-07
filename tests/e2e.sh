#!/usr/bin/env bash
# Encrypted workflow e2e. Delegates to the full server + workers + clients smoke test.
set -euo pipefail
exec "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/smoke.sh"
