#!/usr/bin/env bash
# Blind payment e2e: server + routing worker + Stripe worker + payment client + mock Stripe.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${CARGO_TARGET_DIR:-${ROOT}/target}/debug"
PORT="${PAYMENTS_PORT:-18120}"
STRIPE_PORT="${MOCK_STRIPE_PORT:-12111}"
BASE="http://127.0.0.1:${PORT}"
SECRET="0123456789abcdef0123456789abcdef"
WEBHOOK_KEY="MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY="
WORK="$(mktemp -d)"
PIDS=()

cleanup() {
    for pid in "${PIDS[@]:-}"; do kill "${pid}" 2>/dev/null || true; done
    wait 2>/dev/null || true
    rm -rf "${WORK}"
}
trap cleanup EXIT

fail() { echo "FAIL: $*" >&2; tail -30 "${WORK}/server.log" 2>/dev/null || true; exit 1; }

if [[ -z "${APP_DATABASE_URL:-}" ]]; then
    echo "SKIP: set APP_DATABASE_URL to run the payments e2e"
    exit 0
fi

cat >"${WORK}/rules.json" <<'JSON'
[
  {
    "id": "stripe-only",
    "name": "Route all card payments to Stripe",
    "priority": 10,
    "enabled": true,
    "condition": { "kind": "always" },
    "split": [{ "connector_id": "stripe", "weight": 1 }],
    "fallback": []
  }
]
JSON

(cd "${ROOT}" && cargo build -p server -p routing-worker -p payment-client -p webhook-dispatcher -p analytics-worker >/dev/null \
    && cargo build -p connectors --bin connector-stripe >/dev/null)

WEBHOOK_LOG="${WORK}/webhooks.jsonl"
export WEBHOOK_LOG
python3 "${ROOT}/tests/mock_stripe.py" "${STRIPE_PORT}" >"${WORK}/stripe.log" 2>&1 &
PIDS+=("$!")

APP_DATABASE_URL="${APP_DATABASE_URL}" APP_BIND="127.0.0.1:${PORT}" \
    APP_WEBHOOK_SECRET="${SECRET}" APP_WEBHOOK_ENCRYPTION_KEY="${WEBHOOK_KEY}" \
    "${BIN}/server" >"${WORK}/server.log" 2>&1 &
PIDS+=("$!")
for _ in $(seq 1 80); do curl -sf "${BASE}/health" >/dev/null 2>&1 && break; sleep 0.2; done
curl -sf "${BASE}/health" >/dev/null || fail "server health"

APP_ENGINE_URL="${BASE}" APP_WORKER_ID="routing-1" APP_WORKER_TASK_TYPES="route.decide" \
    APP_ROUTING_RULES="${WORK}/rules.json" APP_WEBHOOK_SECRET="${SECRET}" \
    "${BIN}/routing-worker" >"${WORK}/routing.log" 2>&1 &
PIDS+=("$!")

APP_ENGINE_URL="${BASE}" APP_WORKER_ID="stripe-1" APP_WORKER_TASK_TYPES="stripe.authorize,stripe.capture,stripe.refund,stripe.void,stripe.sync,stripe.payout,stripe.payout_cancel" \
    APP_WEBHOOK_SECRET="${SECRET}" STRIPE_SECRET_KEY="sk_test_mock" \
    STRIPE_BASE_URL="http://127.0.0.1:${STRIPE_PORT}" \
    "${BIN}/connector-stripe" >"${WORK}/stripe-worker.log" 2>&1 &
PIDS+=("$!")

APP_DATABASE_URL="${APP_DATABASE_URL}" \
    APP_WEBHOOK_ENCRYPTION_KEY="${WEBHOOK_KEY}" APP_WEBHOOK_POLL_MS=100 \
    APP_WEBHOOK_BACKOFF_MS=20 \
    "${BIN}/webhook-dispatcher" >"${WORK}/webhook-dispatcher.log" 2>&1 &
PIDS+=("$!")

APP_DATABASE_URL="${APP_DATABASE_URL}" APP_ANALYTICS_INTERVAL_MS=200 \
    "${BIN}/analytics-worker" >"${WORK}/analytics.log" 2>&1 &
PIDS+=("$!")

for id in routing-1 stripe-1; do
    ready=0
    for _ in $(seq 1 80); do
        if curl -sf "${BASE}/v1/keys/${id}" >/dev/null 2>&1; then ready=1; break; fi
        sleep 0.2
    done
    [[ "${ready}" == "1" ]] || { cat "${WORK}/routing.log" "${WORK}/stripe-worker.log"; fail "${id} did not publish prekeys"; }
done
echo "ok: server, routing worker, stripe worker up"

# Generic generated-table CRUD is mounted from generated metadata.
CRUD_ROW="$(curl -sf -X POST "${BASE}/v1/clients" -H 'content-type: application/json' -d '{"name":"crud-e2e"}')" \
    || fail "POST /v1/clients"
CRUD_ID="$(printf '%s' "${CRUD_ROW}" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')"
curl -sf "${BASE}/v1/clients/${CRUD_ID}" | grep -q 'crud-e2e' || fail "GET /v1/clients/{id}"
curl -sf -X PATCH "${BASE}/v1/clients/${CRUD_ID}" -H 'content-type: application/json' \
    -d '{"name":"crud-patched"}' | grep -q 'crud-patched' || fail "PATCH /v1/clients/{id}"
curl -sf "${BASE}/v1/clients?name=crud-patched&limit=5&sort=-created_at" \
    | grep -q 'crud-patched' || fail "filtered list /v1/clients?name="
echo "ok: generated CRUD filters and sort"
[[ "$(curl -s -o /dev/null -w '%{http_code}' -X DELETE "${BASE}/v1/clients/${CRUD_ID}")" == "204" ]] \
    || fail "DELETE /v1/clients/{id}"
[[ "$(curl -s -o /dev/null -w '%{http_code}' "${BASE}/v1/clients/${CRUD_ID}")" == "404" ]] \
    || fail "deleted client still readable"
echo "ok: generated CRUD mounted (/v1/clients list/get/create/patch/delete)"


PSQL_BIN="${PSQL_BIN:-psql}"
if command -v "${PSQL_BIN}" >/dev/null 2>&1; then
    MERCHANT_ID="$("${PSQL_BIN}" "${APP_DATABASE_URL}" -At -c \
        "insert into merchants (id, merchant_code, display_name) values (gen_random_uuid(), 'demo-merchant', 'Demo') on conflict (merchant_code) do update set display_name = excluded.display_name returning id" | head -n1)"
    export APP_MERCHANT_ID="${MERCHANT_ID}"
    echo "ok: demo merchant ${MERCHANT_ID}"
    ENDPOINT_RESPONSE="$(curl -sf -X POST "${BASE}/v1/webhook-endpoints" \
        -H 'content-type: application/json' \
        -d "{\"merchant_id\":\"${MERCHANT_ID}\",\"url\":\"http://127.0.0.1:${STRIPE_PORT}/merchant-webhook\",\"secret\":\"${SECRET}\"}")" \
        || fail "POST /v1/webhook-endpoints"
    ENDPOINT_ID="$(printf '%s' "${ENDPOINT_RESPONSE}" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')"
    printf '%s' "${ENDPOINT_RESPONSE}" | grep -q 'merchant-webhook' \
        || fail "endpoint response missing url"
    echo "ok: merchant webhook endpoint registered"
fi


APP_ENGINE_URL="${BASE}" APP_CLIENT_KEY_ID="payment-client-1" \
    APP_ROUTER_KEY_ID="routing-1" APP_CONNECTOR_KEY_ID="stripe-1" \
    APP_CONNECTOR_ID="stripe" APP_PAYMENT_WORKFLOW="payment-card" \
    timeout 60 "${BIN}/payment-client" >"${WORK}/client.log" 2>&1 \
    || { cat "${WORK}/client.log" "${WORK}/routing.log" "${WORK}/stripe-worker.log"; fail "payment client"; }

grep -q '"state":"RESULT"' "${WORK}/client.log" || { cat "${WORK}/client.log"; fail "no connector result"; }
grep -q 'pi_mock_' "${WORK}/client.log" || { cat "${WORK}/client.log"; fail "missing provider reference"; }
echo "ok: routed payment authorized and decrypted by the client"

WEBHOOK_READY=0
for _ in $(seq 1 120); do
    [[ -s "${WORK}/webhooks.jsonl" ]] && { WEBHOOK_READY=1; break; }
    sleep 0.1
done
[[ "${WEBHOOK_READY}" == "1" ]] || {
    cat "${WORK}/webhook-dispatcher.log" "${WORK}/stripe.log"
    fail "no merchant webhook delivered"
}
python3 - "${WORK}/webhooks.jsonl" "${SECRET}" <<'VERIFY'
import hashlib
import hmac
import json
import sys

path, secret = sys.argv[1], sys.argv[2].encode()
entries = [json.loads(line) for line in open(path, encoding="utf-8") if line.strip()]
types = {json.loads(entry["body"])["type"] for entry in entries}
assert "payment_intent.succeeded" in types, types
for entry in entries:
    signed = f"{entry['timestamp']}.{entry['body']}".encode()
    expected = hmac.new(secret, signed, hashlib.sha256).hexdigest()
    assert hmac.compare_digest(entry["signature"], expected), entry
print(f"verified {len(entries)} signed merchant webhooks: {sorted(types)}")
VERIFY
echo "ok: merchant webhook delivered with a valid signature"
DB_ENDPOINT_DELIVERIES="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
    "select count(*) from merchant_webhook_deliveries where webhook_endpoint_id is not null" | head -n1)"
[[ "${DB_ENDPOINT_DELIVERIES:-0}" -ge 1 ]] || fail "relay did not deliver through the stored endpoint"
echo "ok: relay delivered through the stored endpoint"

[[ "$(curl -s -o /dev/null -w '%{http_code}' -X DELETE "${BASE}/v1/webhook-endpoints/${ENDPOINT_ID}")" == "204" ]] \
    || fail "DELETE /v1/webhook-endpoints/{id}"
if curl -sf "${BASE}/v1/webhook-endpoints" | grep -q "${ENDPOINT_ID}"; then
    fail "disabled endpoint still listed"
fi
echo "ok: webhook endpoint disabled"


if command -v "${PSQL_BIN:-psql}" >/dev/null 2>&1; then
    EXEC_ID="$(grep -o '"execution_id":"[^"]*"' "${WORK}/client.log" | tail -n1 | cut -d'"' -f4)"
    PAYMENT_STATUS="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select status from payment_intents where workflow_execution_id = '${EXEC_ID}'" | head -n1)"
    [[ "${PAYMENT_STATUS}" == "succeeded" ]] || fail "payment status '${PAYMENT_STATUS}', expected succeeded"
    echo "ok: payment intent advanced to succeeded"
    PAYMENT_ID="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select id from payment_intents where workflow_execution_id = '${EXEC_ID}'" | head -n1)"
    ATTEMPTS="$(curl -sf "${BASE}/v1/payments/${PAYMENT_ID}/attempts")" \
        || fail "GET /v1/payments/{id}/attempts"
    printf '%s' "${ATTEMPTS}" | grep -q '"attempt_index":1' || fail "attempt list missing index 1"
    printf '%s' "${ATTEMPTS}" | grep -q '"connector":"stripe"' || fail "attempt list missing connector"
    printf '%s' "${ATTEMPTS}" | grep -q '"status":"captured"' || fail "attempt status is not captured"
    if printf '%s' "${ATTEMPTS}" | grep -q 'ciphertext'; then
        fail "attempt list leaks ciphertext"
    fi
    echo "ok: payment attempts listed without ciphertext"
    REFUND_STATUS="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select status from refunds order by created_at desc limit 1" | head -n1)"
    [[ "${REFUND_STATUS}" == "succeeded" ]] || fail "refund status '${REFUND_STATUS}', expected succeeded"
    echo "ok: refund advanced to succeeded"
    DELIVERY_STATUS="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select status from merchant_webhook_deliveries order by created_at desc limit 1" | head -n1)"
    [[ "${DELIVERY_STATUS}" == "succeeded" ]] || fail "delivery status '${DELIVERY_STATUS}', expected succeeded"
    ATTEMPT_COUNT="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select count(*) from webhook_delivery_attempts" | head -n1)"
    [[ "${ATTEMPT_COUNT}" -ge 1 ]] || fail "no delivery attempt rows"
    echo "ok: webhook delivery recorded with ${ATTEMPT_COUNT} attempt(s)"

    CUSTOMER_ID="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "insert into customers (id, merchant_id, customer_ref, profile_ciphertext) values (gen_random_uuid(), '${APP_MERCHANT_ID}', 'e2e-' || gen_random_uuid(), 'sealed') returning id" | head -n1)"
    MANDATE_ID="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "insert into mandates (id, merchant_id, customer_id, connector, status, currency_ciphertext) values (gen_random_uuid(), '${APP_MERCHANT_ID}', '${CUSTOMER_ID}', 'stripe', 'active', 'sealed') returning id" | head -n1)"
    MANDATE_VIEW="$(curl -sf -X POST "${BASE}/v1/mandates/${MANDATE_ID}/revoke")" \
        || fail "POST /v1/mandates/{id}/revoke"
    printf '%s' "${MANDATE_VIEW}" | grep -q '"status":"revoked"' \
        || fail "mandate status is not revoked"
    MANDATE_REVOKED_AT="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select revoked_at is not null from mandates where id = '${MANDATE_ID}'" | head -n1)"
    [[ "${MANDATE_REVOKED_AT}" == "t" ]] || fail "mandate revoked_at was not recorded"
    curl -sf -X POST "${BASE}/v1/mandates/${MANDATE_ID}/revoke" >/dev/null \
        || fail "retried revoke is not idempotent"
    echo "ok: mandate revoked with a timestamp"
    APP_ENGINE_URL="${BASE}" APP_CLIENT_KEY_ID="payment-client-2" \
        APP_ROUTER_KEY_ID="routing-1" APP_CONNECTOR_KEY_ID="stripe-1" \
        APP_CONNECTOR_ID="stripe" APP_PAYMENT_WORKFLOW="payment-card" \
        APP_OPERATION="void" APP_MERCHANT_ID="${APP_MERCHANT_ID}" \
        timeout 60 "${BIN}/payment-client" >"${WORK}/void.log" 2>&1 \
        || { cat "${WORK}/void.log"; fail "void payment client"; }
    grep -q '"state":"VOIDED"' "${WORK}/void.log" || { cat "${WORK}/void.log"; fail "void did not complete"; }
    VOID_STATUS="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select status from payment_intents order by created_at desc limit 1" | head -n1)"
    [[ "${VOID_STATUS}" == "canceled" ]] || fail "void status '${VOID_STATUS}', expected canceled"
    echo "ok: void advanced to canceled"
    APP_ENGINE_URL="${BASE}" APP_CLIENT_KEY_ID="payment-client-3" \
        APP_ROUTER_KEY_ID="routing-1" APP_CONNECTOR_KEY_ID="stripe-1" \
        APP_CONNECTOR_ID="stripe" APP_PAYMENT_WORKFLOW="payment-card" \
        APP_OPERATION="sync" APP_MERCHANT_ID="${APP_MERCHANT_ID}" \
        timeout 60 "${BIN}/payment-client" >"${WORK}/sync.log" 2>&1 \
        || { cat "${WORK}/sync.log"; fail "sync payment client"; }
    grep -q '"state":"SYNCED"' "${WORK}/sync.log" || { cat "${WORK}/sync.log"; fail "sync did not complete"; }
    grep -q 'succeeded' "${WORK}/sync.log" || { cat "${WORK}/sync.log"; fail "sync result missing provider state"; }
    SYNC_EXEC_ID="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select sync_execution_id from payment_intents order by created_at desc limit 1" | head -n1)"
    [[ -n "${SYNC_EXEC_ID}" ]] || fail "sync execution id was not recorded"
    echo "ok: provider sync returned the sealed provider state"
    APP_ENGINE_URL="${BASE}" APP_CLIENT_KEY_ID="payment-client-4" \
        APP_ROUTER_KEY_ID="routing-1" APP_CONNECTOR_KEY_ID="stripe-1" \
        APP_CONNECTOR_ID="stripe" APP_PAYMENT_WORKFLOW="payment-card" \
        APP_OPERATION="refund-sync" APP_MERCHANT_ID="${APP_MERCHANT_ID}" \
        timeout 90 "${BIN}/payment-client" >"${WORK}/refund-sync.log" 2>&1 \
        || { cat "${WORK}/refund-sync.log"; fail "refund sync client"; }
    grep -q '"state":"REFUND_SYNCED"' "${WORK}/refund-sync.log" \
        || { cat "${WORK}/refund-sync.log"; fail "refund sync did not complete"; }
    grep -q 'succeeded' "${WORK}/refund-sync.log" \
        || { cat "${WORK}/refund-sync.log"; fail "refund sync missing provider state"; }
    REFUND_SYNC_ID="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select sync_execution_id from refunds order by created_at desc limit 1" | head -n1)"
    [[ -n "${REFUND_SYNC_ID}" ]] || fail "refund sync execution id was not recorded"
    echo "ok: refund sync returned the sealed provider state"
    APP_ENGINE_URL="${BASE}" APP_CLIENT_KEY_ID="payment-client-5" \
        APP_ROUTER_KEY_ID="routing-1" APP_CONNECTOR_KEY_ID="stripe-1" \
        APP_CONNECTOR_ID="stripe" APP_PAYMENT_WORKFLOW="payment-card" \
        APP_OPERATION="payout" APP_MERCHANT_ID="${APP_MERCHANT_ID}" \
        timeout 90 "${BIN}/payment-client" >"${WORK}/payout.log" 2>&1 \
        || { cat "${WORK}/payout.log"; fail "payout client"; }
    grep -q '"state":"PAYOUT_CANCELED"' "${WORK}/payout.log" \
        || { cat "${WORK}/payout.log"; fail "payout was not canceled"; }
    PAYOUT_STATUS="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select status from payouts order by created_at desc limit 1" | head -n1)"
    [[ "${PAYOUT_STATUS}" == "canceled" ]] || fail "payout status '${PAYOUT_STATUS}', expected canceled"
    PAYOUT_CANCELED_AT="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select canceled_at is not null from payouts order by created_at desc limit 1" | head -n1)"
    [[ "${PAYOUT_CANCELED_AT}" == "t" ]] || fail "payout canceled_at was not recorded"
    PAYOUT_VIEW="$(curl -sf "${BASE}/v1/payouts/$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c "select id from payouts order by created_at desc limit 1" | head -n1)")" \
        || fail "GET /v1/payouts/{id}"
    printf '%s' "${PAYOUT_VIEW}" | grep -q '"status":"canceled"' || fail "payout view is not canceled"
    echo "ok: payout created then canceled through the connector"
    ROLLUP_DOMAINS="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select count(distinct split_part(metric, '.', 1)) from analytics_daily_rollups where event_count >= 1" | head -n1)"
    [[ "${ROLLUP_DOMAINS}" -ge 3 ]] || fail "analytics covers ${ROLLUP_DOMAINS} domains, expected 3"
    ROLLUP_PAYMENTS="$("${PSQL_BIN:-psql}" "${APP_DATABASE_URL}" -At -c \
        "select coalesce(sum(event_count), 0) from analytics_daily_rollups where metric like 'payment.%'" | head -n1)"
    [[ "${ROLLUP_PAYMENTS}" -ge 1 ]] || fail "analytics has no payment counts"
    echo "ok: analytics rollups cover payment, refund and payout"
fi


if grep -q 'tok_mock' "${WORK}/server.log"; then fail "server log leaked the payment token"; fi
if command -v psql >/dev/null 2>&1; then
    dump="$(psql "${APP_DATABASE_URL}" -At -c "select coalesce(string_agg(input_ciphertext,' '),'') from task_instances")"
    [[ "${dump}" == *"tok_mock"* ]] && fail "control database stored plaintext payment data"
    echo "ok: control database and server log contain ciphertext only"
fi

echo "payments e2e: blind routing + Stripe worker complete"
