# 0007 — Webhook results

Status: Implemented (`webhooks`)

## Objective
Authenticate worker results without a bearer token while keeping the body opaque.

## Design
`ResultRequest` carries `task_id`, `success`, `output_ciphertext`, `output_key_id`, an
optional control token and a hex signature. `WebhookSigner` computes HMAC-SHA256 over a
canonical, length-prefixed encoding of those fields (including every control-token field).
`WebhookClient` delivers with a timeout and one retry.

## Guarantees
- Tampered ciphertext, key id or control token fails verification.
- Missing control token changes the signature.
- Malformed hex fails closed.
- The server verifies before recording a result or advancing the DAG.

## Leakage
Task id, success flag, output size, timing.

## Deferred
- Backoff between retries.
- Per-worker key rotation.
