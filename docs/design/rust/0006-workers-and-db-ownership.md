# 0006 — Workers and database ownership

Status: Implemented

## Objective
Workers, not the server, own the application database. The server stores orchestration
metadata and ciphertext; workers decrypt, execute and re-encrypt.

## Design
`apps/worker` loads `[worker]` settings, connects its own SQLx pool, claims tasks from
`POST /v1/tasks/claim` filtered by `task_types`, runs the task, and posts a signed result to
`/v1/tasks/{id}/result`. The control server is configured with a control database only; its
settings have no application database URL.

## Current behaviour
At boot the worker generates an identity, signed prekey and one-time prekey, then publishes
only the public bundle to `/v1/keys/{worker_id}`. On claim it opens the task's
`signal::PreKeyMessage` with X3DH responder derivation, decrypts in memory, executes, and
seals the result to `task.result_key_id` as a fresh prekey message. Results are signed and
posted to `/v1/tasks/{id}/result`. The worker never writes plaintext to the control plane.

## Guarantees
- Worker pool is created inside the worker process.
- Server config has no `worker.database_url` usage.
- Task payloads reach the worker as ciphertext; the worker never writes plaintext to the
  control plane.

## Deferred
- Real per-task session binding and key provisioning.
- Concurrency loop beyond one task per tick.
