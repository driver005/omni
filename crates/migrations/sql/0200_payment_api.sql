-- Blind payments REST surface.
--
-- The payment API stores only routing metadata: the sealed request payload, the key
-- ids that identify its recipient, and the execution that processes it. Nothing here
-- is plaintext card data.
--
-- `payload_ciphertext` holds the whole sealed create/confirm payload, so the legacy
-- `amount_ciphertext`/`currency_ciphertext` pair stays untouched and opaque.
-- `workflow_execution_id` links an intent or refund to the orchestrator execution
-- that advances it.

ALTER TABLE payment_intents
    ADD COLUMN payload_ciphertext     TEXT NOT NULL DEFAULT '',
    ADD COLUMN payload_key_id         TEXT NOT NULL DEFAULT '',
    ADD COLUMN result_key_id          TEXT NOT NULL DEFAULT '',
    ADD COLUMN workflow_execution_id  UUID;

ALTER TABLE refunds
    ADD COLUMN result_key_id          TEXT NOT NULL DEFAULT '',
    ADD COLUMN workflow_execution_id  UUID;

CREATE INDEX payment_intents_workflow_execution_id_idx
    ON payment_intents (workflow_execution_id);
CREATE INDEX refunds_workflow_execution_id_idx
    ON refunds (workflow_execution_id);
