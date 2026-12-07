-- Refund sync: pull the provider's refund state without changing the local status.
--
-- The result is sealed to the requester, so the server never reads the provider state.

ALTER TABLE refunds
    ADD COLUMN sync_execution_id UUID;

CREATE INDEX refunds_sync_execution_id_idx
    ON refunds (sync_execution_id);
