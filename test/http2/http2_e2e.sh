#!/usr/bin/env bash
# End-to-end test: boot the real plugin host with the HTTP/2 protocol plugin and
# exercise it over TLS with curl. Fails the build on regression, prints the
# server log tail on any failure.
set -euo pipefail

PORT="${HTTP2_E2E_PORT:-18081}"
HOST="127.0.0.1"
BASE="https://${HOST}:${PORT}"

fail() {
    echo "FAIL: $*" >&2
    exit 1
}

pass() {
    echo "PASS: $*"
}

# --------------------------------------------------------------------------
# Runfiles resolution
# --------------------------------------------------------------------------
# Bazel sets RUNFILES_DIR to the runfiles root (which contains the workspace
# directory); TEST_SRCDIR points at the same root. Files live under
# <root>/<workspace>/<repo-relative-path>.
RUNFILES_ROOT="${TEST_SRCDIR:-${RUNFILES_DIR:-}}"
[[ -n "${RUNFILES_ROOT}" ]] || fail "TEST_SRCDIR / RUNFILES_DIR not set (not running under bazel test?)"
WS="${TEST_WORKSPACE:-_main}"

rlocation() {
    local rel="$1"
    if [[ -f "${RUNFILES_ROOT}/${WS}/${rel}" ]]; then
        printf '%s\n' "${RUNFILES_ROOT}/${WS}/${rel}"
        return 0
    fi
    # Tolerate a root that already includes the workspace directory.
    if [[ -f "${RUNFILES_ROOT}/${rel}" ]]; then
        printf '%s\n' "${RUNFILES_ROOT}/${rel}"
        return 0
    fi
    local manifest="${RUNFILES_MANIFEST_FILE:-${RUNFILES_ROOT}/MANIFEST}"
    if [[ -f "${manifest}" ]]; then
        local line
        line="$(grep -m1 -E "^(${WS}|_main)/${rel} " "${manifest}" || true)"
        if [[ -n "${line}" ]]; then
            printf '%s\n' "${line#* }"
            return 0
        fi
    fi
    return 1
}

SERVER_BIN="$(rlocation "include/plugin/example_server")" \
    || fail "server binary not found in runfiles ($RUNFILES_ROOT/$WS/include/plugin/example_server)"
HTTP2_SO="$(rlocation "plugins/protocol/http2/libhttp2_protocol_plugin.so")" \
    || fail "http2 plugin .so not found in runfiles ($RUNFILES_ROOT/$WS/plugins/protocol/http2/libhttp2_protocol_plugin.so)"

# The notes plugin is Postgres-backed. Discover it from runfiles (the data
# label) or from HTTP2_E2E_PLUGIN_DIR when running the script outside Bazel.
NOTES_SO=""
for candidate in \
    "plugins/notes/libnotes_plugin.so" \
    "plugins/notes/notes_plugin.so"; do
    if found="$(rlocation "${candidate}")"; then
        NOTES_SO="${found}"
        break
    fi
done
if [[ -z "${NOTES_SO}" && -n "${HTTP2_E2E_PLUGIN_DIR:-}" ]]; then
    for candidate in "${HTTP2_E2E_PLUGIN_DIR}"/*notes*.so; do
        [[ -e "${candidate}" ]] || continue
        NOTES_SO="${candidate}"
        break
    done
fi

# Notes cases run only when the plugin .so is in runfiles AND NOTES_PG_DSN is
# set. The plugin reads DATABASE_URL, so the harness exports
# DATABASE_URL="$NOTES_PG_DSN" for the server (see below).
NOTES_PG_DSN="${NOTES_PG_DSN:-}"
RUN_NOTES=0
if [[ -n "${NOTES_SO}" && -n "${NOTES_PG_DSN}" ]]; then
    RUN_NOTES=1
fi

# --------------------------------------------------------------------------
# Workspace: CWD == TEST_TMPDIR so the server's ./server.crt lands there.
# --------------------------------------------------------------------------
WORK="${TEST_TMPDIR:-$(mktemp -d)}/http2_e2e"
rm -rf "${WORK}"
mkdir -p "${WORK}/plugins"

cp "${HTTP2_SO}" "${WORK}/plugins/"
if [[ -n "${NOTES_SO}" ]]; then
    cp "${NOTES_SO}" "${WORK}/plugins/"
fi

CERT="${WORK}/server.crt"
KEY="${WORK}/server.key"
openssl req -x509 -newkey rsa:2048 -sha256 -days 2 -nodes \
    -keyout "${KEY}" -out "${CERT}" \
    -subj "/CN=${HOST}" -addext "subjectAltName=IP:${HOST}" \
    >/dev/null 2>&1 || fail "openssl could not mint a dev cert"

CONFIG="${WORK}/config.toml"
cat > "${CONFIG}" <<EOF
[plugins.http2]
type = "protocol"
host = "${HOST}"
port = ${PORT}
cert = "${CERT}"
key = "${KEY}"
EOF

LOG="${WORK}/server.log"
: > "${LOG}"

dump_log() {
    echo "----- server log (tail -80) -----" >&2
    tail -n 80 "${LOG}" >&2 || true
    echo "---------------------------------"
}

SERVER_PID=""
cleanup() {
    local rc=$?
    if [[ -n "${SERVER_PID}" ]] && kill -0 "${SERVER_PID}" 2>/dev/null; then
        kill -TERM "${SERVER_PID}" 2>/dev/null || true
        wait "${SERVER_PID}" 2>/dev/null || true
    fi
    if ((rc != 0)); then
        dump_log
    fi
    return "${rc}"
}
trap cleanup EXIT

cd "${WORK}"
# Bazel-built plugin .so files may carry DT_NEEDED entries for dependencies
# staged under runfiles `_solib_*` dirs; copying the plugin out of the tree
# means those must be findable by dlopen.
for solib in "${RUNFILES_ROOT}/${WS}"/_solib_* "${RUNFILES_ROOT}"/_solib_*; do
    if [[ -d "${solib}" ]]; then
        export LD_LIBRARY_PATH="${solib}${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"
    fi
done
# The notes plugin reads DATABASE_URL (libpq keyword/value DSN). Only export it
# when a DSN was supplied; NOTES_PG_DSN itself stays for the skip messaging.
if [[ -n "${NOTES_PG_DSN}" ]]; then
    export DATABASE_URL="${NOTES_PG_DSN}"
fi
"${SERVER_BIN}" "${WORK}/plugins" "${CONFIG}" >>"${LOG}" 2>&1 &
SERVER_PID=$!

# --------------------------------------------------------------------------
# Wait for readiness (bounded ~10s)
# --------------------------------------------------------------------------
ready=0
for _ in $(seq 1 50); do
    if ! kill -0 "${SERVER_PID}" 2>/dev/null; then
        fail "server exited during startup (pid ${SERVER_PID})"
    fi
    if curl -sk --http2 --max-time 2 -o /dev/null "${BASE}/health" 2>/dev/null; then
        ready=1
        break
    fi
    sleep 0.2
done
((ready == 1)) || fail "server did not answer ${BASE}/health within 10s"
pass "server is up on ${BASE}"

# --------------------------------------------------------------------------
# 1. GET /health
# --------------------------------------------------------------------------
health_body="${WORK}/health.body"
health_meta="$(curl -sk --http2 -o "${health_body}" -w '%{http_code} %{http_version}' "${BASE}/health")"
[[ "${health_meta}" == "200 2" ]] || fail "GET /health -> '${health_meta}', expected '200 2' (HTTP/2)"
grep -Fq '"status":"ok"' "${health_body}" || fail "GET /health body missing {\"status\":\"ok\"}: $(cat "${health_body}")"
pass "GET /health -> 200 over HTTP/2, body is {\"status\":\"ok\"}"

# --------------------------------------------------------------------------
# 2. Unknown route -> 404
# --------------------------------------------------------------------------
notfound_code="$(curl -sk --http2 -o /dev/null -w '%{http_code}' "${BASE}/nonexistent")"
[[ "${notfound_code}" == "404" ]] || fail "GET /nonexistent -> ${notfound_code}, expected 404"
pass "GET /nonexistent -> 404"

# --------------------------------------------------------------------------
# 3. Keep-alive: one curl invocation, three URLs, three 200s
# --------------------------------------------------------------------------
ka_codes="$(curl -sk --http2 -o /dev/null -o /dev/null -o /dev/null \
    -w '%{http_code}\n' \
    "${BASE}/health" "${BASE}/health" "${BASE}/health")"
if [[ "${ka_codes}" != $'200\n200\n200' ]]; then
    fail "keep-alive 3x /health -> '${ka_codes}', expected three 200s"
fi
pass "keep-alive: one curl invocation, 3 URLs -> 200/200/200"

# --------------------------------------------------------------------------
# 4. Concurrency: 6 simultaneous curls
# --------------------------------------------------------------------------
conc_dir="${WORK}/concurrent"
mkdir -p "${conc_dir}"
conc_pids=()
for i in 1 2 3 4 5 6; do
    (
        code="$(curl -sk --http2 --max-time 10 -o /dev/null -w '%{http_code}' "${BASE}/health")"
        printf '%s' "${code}" > "${conc_dir}/${i}.code"
    ) &
    conc_pids+=("$!")
done
for pid in "${conc_pids[@]}"; do
    wait "${pid}" || true
done
for i in 1 2 3 4 5 6; do
    code="$(cat "${conc_dir}/${i}.code" 2>/dev/null || echo missing)"
    [[ "${code}" == "200" ]] || fail "concurrent request ${i} -> '${code}', expected 200"
done
pass "concurrent: 6 parallel /health requests -> all 200"

# --------------------------------------------------------------------------
# Notes plugin cases (Postgres-backed; gated on plugin .so + NOTES_PG_DSN)
# --------------------------------------------------------------------------
note_id=""
if [[ -z "${NOTES_SO}" ]]; then
    echo "SKIP notes: libnotes_plugin.so not in runfiles (add //plugins/notes:notes_plugin to data)"
elif ((RUN_NOTES == 0)); then
    echo "SKIP notes: NOTES_PG_DSN not set"
else
    pass "notes plugin found: ${NOTES_SO}"

    extract_id() {
        grep -oE '"id"[[:space:]]*:[[:space:]]*("[^"]*"|[0-9]+)' | head -n1 \
            | sed -E 's/.*:[[:space:]]*//; s/^"//; s/"$//'
    }

    # 5a. POST /notes -> 201
    title="e2e-note-$$"
    post_body="${WORK}/post.json"
    printf '{"title":"%s","body":"hello from http2 e2e"}' "${title}" > "${post_body}"
    post_resp="${WORK}/post.resp"
    post_code="$(curl -sk --http2 -o "${post_resp}" -w '%{http_code}' \
        -X POST -H 'content-type: application/json' --data-binary "@${post_body}" \
        "${BASE}/notes")"
    [[ "${post_code}" == "201" ]] || fail "POST /notes -> ${post_code}, expected 201: $(cat "${post_resp}")"
    note_id="$(extract_id < "${post_resp}" || true)"
    pass "POST /notes -> 201"

    # 5b. GET /notes contains it
    list_body="${WORK}/notes.json"
    list_code="$(curl -sk --http2 -o "${list_body}" -w '%{http_code}' "${BASE}/notes")"
    [[ "${list_code}" == "200" ]] || fail "GET /notes -> ${list_code}, expected 200"
    grep -Fq "${title}" "${list_body}" || fail "GET /notes does not contain '${title}': $(cat "${list_body}")"
    if [[ -z "${note_id}" ]]; then
        note_id="$(extract_id < "${list_body}" || true)"
    fi
    [[ -n "${note_id}" ]] || fail "could not determine note id from POST response or GET /notes"
    pass "GET /notes -> 200, array contains '${title}' (id=${note_id})"

    # 5c. PATCH /notes/:id -> 200
    patch_body="${WORK}/patch.json"
    printf '{"title":"%s-updated"}' "${title}" > "${patch_body}"
    patch_code="$(curl -sk --http2 -o /dev/null -w '%{http_code}' \
        -X PATCH -H 'content-type: application/json' --data-binary "@${patch_body}" \
        "${BASE}/notes/${note_id}")"
    [[ "${patch_code}" == "200" ]] || fail "PATCH /notes/${note_id} -> ${patch_code}, expected 200"
    pass "PATCH /notes/${note_id} -> 200"

    # 5d. DELETE /notes/:id -> 204
    delete_code="$(curl -sk --http2 -o /dev/null -w '%{http_code}' \
        -X DELETE "${BASE}/notes/${note_id}")"
    [[ "${delete_code}" == "204" ]] || fail "DELETE /notes/${note_id} -> ${delete_code}, expected 204"
    pass "DELETE /notes/${note_id} -> 204"

    # 5e. GET /notes/:id after delete -> 404
    gone_code="$(curl -sk --http2 -o /dev/null -w '%{http_code}' "${BASE}/notes/${note_id}")"
    [[ "${gone_code}" == "404" ]] || fail "GET /notes/${note_id} after DELETE -> ${gone_code}, expected 404"
    pass "GET /notes/${note_id} after DELETE -> 404"

    # 6. 100 KiB POST body, round-tripped without truncation
    payload_bytes=102400
    big_body="${WORK}/big.json"
    {
        printf '{"title":"e2e-big-%s","body":"' "$$"
        head -c "${payload_bytes}" /dev/zero | tr '\0' 'z'
        printf '"}'
    } > "${big_body}"
    actual_bytes="$(wc -c < "${big_body}")"
    ((actual_bytes > payload_bytes)) || fail "big body generation produced ${actual_bytes} bytes"

    big_resp="${WORK}/big.resp"
    big_code="$(curl -sk --http2 -o "${big_resp}" -w '%{http_code}' \
        --max-time 30 -H 'content-type: application/json' --data-binary "@${big_body}" \
        "${BASE}/notes")"
    [[ "${big_code}" == "201" || "${big_code}" == "200" ]] \
        || fail "POST /notes with 100 KiB body -> ${big_code}, expected 200/201: $(head -c 512 "${big_resp}")"
    pass "POST /notes with 100 KiB body -> ${big_code}"

    big_id="$(extract_id < "${big_resp}" || true)"
    if [[ -n "${big_id}" ]]; then
        roundtrip="${WORK}/big.roundtrip"
        rt_code="$(curl -sk --http2 -o "${roundtrip}" -w '%{http_code}' "${BASE}/notes/${big_id}")"
        [[ "${rt_code}" == "200" ]] || fail "GET /notes/${big_id} -> ${rt_code}, expected 200"
        echoed="$(tr -cd 'z' < "${roundtrip}" | wc -c | tr -d '[:space:]')"
        [[ "${echoed}" -eq "${payload_bytes}" ]] \
            || fail "round-tripped body has ${echoed} 'z' bytes, expected ${payload_bytes} (truncation?)"
        pass "GET /notes/${big_id} round-trips the 100 KiB body intact"
    else
        echo "PASS: 100 KiB POST accepted (no id in response; round-trip check skipped)"
    fi
fi

# --------------------------------------------------------------------------
# 7. Graceful shutdown on SIGTERM
# --------------------------------------------------------------------------
kill -TERM "${SERVER_PID}" 2>/dev/null || fail "could not signal server pid ${SERVER_PID}"
set +e
wait "${SERVER_PID}"
server_rc=$?
set -e
SERVER_PID=""
[[ "${server_rc}" -eq 0 ]] || fail "server exit code after SIGTERM was ${server_rc}, expected 0"

if grep -E -n 'Segmentation|Aborted|close\(\) timed out' "${LOG}" >/dev/null; then
    grep -E -n 'Segmentation|Aborted|close\(\) timed out' "${LOG}" >&2 || true
    fail "server log contains a crash/teardown marker"
fi
pass "SIGTERM -> clean exit 0, no crash markers in log"

echo "PASS: http2 e2e complete"
