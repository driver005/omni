# 0011 — Migrations and control schema

Status: Implemented

## Objective
Make SQL the source of truth for generated artifacts while keeping plaintext out of the
server database.

## Schema
`0001_control.sql` creates clients, api_keys, key_bundles, messages, workflows,
workflow_executions, task_instances, edges, join_children, decisions.
`0002_outbox.sql` adds the outbox.
`0003_engine.sql` adds branch_index, join_node_id, iteration and child_execution_id.

Every payload column ends in `_ciphertext`; `SchemaGraph::normalize` marks those encrypted.
Routing metadata (ids, status, task type, node id, key ids, timestamps) is plaintext by
design.

## Code generation
`schema::MigrationIntrospector` parses the SQL without a database and produces the
`SchemaGraph`, which `xtask generate` feeds to the REST generator. CI runs the same path and
fails on a diff.

## Guarantees
- No plaintext payload columns (asserted by the introspector test and the schema scan).
- Migrations are embedded with `sqlx::migrate!` and applied at server boot.
