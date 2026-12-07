-- Destination key for a task result. The worker encrypts its output to this key id, so the
-- server never sees plaintext and never needs the client's private key.
ALTER TABLE task_instances
    ADD COLUMN result_key_id TEXT NOT NULL DEFAULT '';
