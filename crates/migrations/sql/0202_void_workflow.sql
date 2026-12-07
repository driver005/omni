-- Void runs as its own connector workflow.
ALTER TABLE payment_intents
    ADD COLUMN void_execution_id UUID;

CREATE INDEX payment_intents_void_execution_id_idx
    ON payment_intents (void_execution_id);
