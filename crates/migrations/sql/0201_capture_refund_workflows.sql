-- Connector workflows for capture and refund.
--
-- The intent records which connector namespace owns its attempts so the API can build a
-- capture/refund task type without seeing payment data. Execution ids link each phase to the
-- orchestrator run that advances it.

ALTER TABLE payment_intents
    ADD COLUMN connector_id         TEXT NOT NULL DEFAULT '',
    ADD COLUMN capture_execution_id UUID,
    ADD COLUMN refund_execution_id  UUID;

ALTER TABLE refunds
    ADD COLUMN connector_id TEXT NOT NULL DEFAULT '';

CREATE INDEX payment_intents_capture_execution_id_idx
    ON payment_intents (capture_execution_id);
CREATE INDEX payment_intents_refund_execution_id_idx
    ON payment_intents (refund_execution_id);
