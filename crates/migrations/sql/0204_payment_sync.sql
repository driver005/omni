-- Provider sync: pull the latest state for an intent without changing local status.
--
-- The server stays blind: the sync result is sealed to the requester's key and the local status
-- only moves when a lifecycle action asks for it.

ALTER TABLE payment_intents
    ADD COLUMN sync_execution_id UUID;

CREATE INDEX payment_intents_sync_execution_id_idx
    ON payment_intents (sync_execution_id);
