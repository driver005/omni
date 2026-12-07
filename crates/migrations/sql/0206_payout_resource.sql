-- Merchant payouts: connector binding plus the executions that advance them.

ALTER TABLE payouts
    ADD COLUMN connector_id TEXT NOT NULL DEFAULT '',
    ADD COLUMN result_key_id TEXT NOT NULL DEFAULT '',
    ADD COLUMN workflow_execution_id UUID,
    ADD COLUMN cancel_execution_id UUID;

CREATE INDEX payouts_workflow_execution_id_idx ON payouts (workflow_execution_id);
CREATE INDEX payouts_cancel_execution_id_idx ON payouts (cancel_execution_id);
