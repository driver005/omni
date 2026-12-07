-- Columns the blind DAG engine needs to persist control metadata.
-- No payload is added: branch/join/iteration are routing control, not content.

ALTER TABLE task_instances
    ADD COLUMN branch_index INTEGER,
    ADD COLUMN join_node_id TEXT,
    ADD COLUMN iteration INTEGER NOT NULL DEFAULT 0;

CREATE INDEX task_instances_join_idx
    ON task_instances (workflow_execution_id, join_node_id);

ALTER TABLE workflow_executions
    ADD COLUMN child_execution_id UUID;
