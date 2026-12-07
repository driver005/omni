# 0005 — Blind orchestrator DAG

Status: Implemented (`orchestrator`)

## Objective
Conductor-style workflow execution over control metadata only: fork, join, switch, loops,
sub-workflows and events, with no plaintext payload on the server.

## Design
Every task has a control plane (node id, type, status, attempt, iteration, branch index,
join node, lease) and a payload plane (`*_ciphertext`, `*_key_id`). The engine walks the DAG
on control fields and copies ciphertext strings between tasks.

| Node | Server action | Worker returns |
|---|---|---|
| TASK | create one task | result ciphertext |
| FORK | one task per branch, same ciphertext, `branch_index` set | - |
| JOIN | evaluate All/Any/Quorum(k), then advance | ciphertext inputs |
| SWITCH | verify MAC, activate `branch_id` edge | signed branch id |
| DO_WHILE | repeat until `continue_loop` false, capped | signed flag + ciphertext |
| DYNAMIC_FORK | create `branch_count` tasks | signed count + ciphertexts |
| SUB_WORKFLOW | create child execution, store id | - |
| EVENT | append outbox event | - |
| TERMINATE | complete execution | - |

## Guarantees
- Duplicate results advance the DAG once.
- Retry until `max_attempts`, then fail per join policy.
- Control tokens are HMAC-verified before any branch decision.
- No payload string is logged; `tracing` fields are ids, kinds, status and attempt counts.

## Leakage
DAG shape, task types, branch/iteration counts, timings, ciphertext sizes.

## Deferred
- Pause/resume/retry/restart/terminate/reconcile control endpoints.
- Child completion propagation for SUB_WORKFLOW.
