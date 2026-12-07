#!/usr/bin/env bash
# End-to-end: one server, two workers, two clients, real PostgreSQL.
# Verifies Signal task sealing, worker decryption/re-encryption, result decryption,
# and that the control database holds no plaintext payload.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${CARGO_TARGET_DIR:-${ROOT}/target}/debug"
PORT="${SMOKE_PORT:-18100}"
BASE="http://127.0.0.1:${PORT}"
SECRET="0123456789abcdef0123456789abcdef"
WORK="$(mktemp -d)"
SERVER_PID=""
PIDS=()

cleanup() {
    for pid in "${PIDS[@]:-}"; do kill "${pid}" 2>/dev/null || true; done
    [[ -n "${SERVER_PID}" ]] && kill "${SERVER_PID}" 2>/dev/null || true
    wait 2>/dev/null || true
    rm -rf "${WORK}"
}
trap cleanup EXIT

fail() { echo "FAIL: $*" >&2; [[ -f "${WORK}/server.log" ]] && tail -40 "${WORK}/server.log"; exit 1; }

if [[ -z "${APP_DATABASE_URL:-}" ]]; then
    echo "SKIP: set APP_DATABASE_URL (PostgreSQL) to run the smoke test"
    exit 0
fi

(cd "${ROOT}" && cargo build -p server -p worker -p client >/dev/null)

APP_DATABASE_URL="${APP_DATABASE_URL}" APP_BIND="127.0.0.1:${PORT}" \
    APP_WEBHOOK_SECRET="${SECRET}" \
    "${BIN}/server" >"${WORK}/server.log" 2>&1 &
SERVER_PID=$!

for _ in $(seq 1 80); do
    curl -sf "${BASE}/health" >/dev/null 2>&1 && break
    sleep 0.2
done
curl -sf "${BASE}/health" | grep -q '"status":"ok"' || fail "server health"
echo "ok: server up on ${BASE} with PostgreSQL"

for id in worker-1 worker-2; do
    APP_DATABASE_URL="${APP_DATABASE_URL}" APP_ENGINE_URL="${BASE}" \
        APP_WORKER_ID="${id}" APP_WORKER_TASK_TYPES="echo-${id}" \
        APP_WEBHOOK_SECRET="${SECRET}" \
        "${BIN}/worker" >"${WORK}/${id}.log" 2>&1 &
    PIDS+=("$!")
done
echo "ok: two workers started"

for id in worker-1 worker-2; do
    ready=0
    for _ in $(seq 1 100); do
        if curl -sf "${BASE}/v1/keys/${id}" >/dev/null 2>&1; then ready=1; break; fi
        sleep 0.2
    done
    [[ "${ready}" == "1" ]] || { tail -20 "${WORK}/${id}.log"; fail "${id} did not publish a prekey bundle"; }
done
echo "ok: both workers published public prekey bundles"

run_client() {
    local worker="$1" client="$2" name="$3"
    APP_ENGINE_URL="${BASE}" APP_CLIENT_KEY_ID="${client}" APP_WORKER_KEY_ID="${worker}" \
        APP_TASK_TYPE="echo-${worker}" APP_WORKFLOW_NAME="${name}" \
        "${BIN}/client" >"${WORK}/${client}.log" 2>&1 || { cat "${WORK}/${client}.log"; fail "client ${client}"; }
    grep -q '"state":"DECRYPTED"' "${WORK}/${client}.log" || { cat "${WORK}/${client}.log"; fail "client ${client} did not decrypt a result"; }
    grep -q '"result":"COMPLETED"' "${WORK}/${client}.log" || fail "client ${client} did not observe completion"
    echo "ok: ${client} -> ${worker} completed and decrypted its sealed result"
}

run_client worker-1 client-1 demo-1
run_client worker-2 client-2 demo-2

grep -q 'claimed opaque task' "${WORK}/worker-1.log" || fail "worker-1 never claimed"
grep -q 'claimed opaque task' "${WORK}/worker-2.log" || fail "worker-2 never claimed"
echo "ok: both workers claimed encrypted tasks"

if grep -q 'PLAINTEXT_MARKER_DO_NOT_LEAK' "${WORK}/server.log"; then
    fail "server log leaked plaintext"
fi
if command -v psql >/dev/null 2>&1; then
    dump="$(psql "${APP_DATABASE_URL}" -At -c \
        "select coalesce(string_agg(input_ciphertext, ' '), '') || coalesce(string_agg(coalesce(output_ciphertext,''), ' '), '') from task_instances")"
    if [[ "${dump}" == *"PLAINTEXT_MARKER_DO_NOT_LEAK"* ]]; then
        fail "control database stored plaintext payload"
    fi
    echo "ok: control database contains ciphertext only"
fi

echo "smoke: server + 2 workers + 2 clients are working with end-to-end encryption"
