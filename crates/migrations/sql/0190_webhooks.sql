-- Merchant webhook delivery log.
--
-- Distinct from the control-plane `outbox` in 0002_outbox.sql: the outbox is the
-- internal relay, these tables track per-endpoint delivery to merchants.
-- The blind server reads ids, status, event type/id, attempt counts, response
-- status, error codes and timestamps; it never reads payloads or signatures.
--
-- Status lists:
--   merchant_webhook_deliveries.status      pending | in_progress | succeeded | failed | exhausted | canceled
--   webhook_delivery_attempts.status        succeeded | failed | timeout
--
-- `webhook_endpoint_id` is SET NULL on delete so delivery history survives endpoint
-- removal.

CREATE TABLE merchant_webhook_deliveries (
    id                  UUID        PRIMARY KEY,
    merchant_id         UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    webhook_endpoint_id UUID        REFERENCES webhook_endpoints (id) ON DELETE SET NULL,
    event_id            TEXT        NOT NULL,
    event_type          TEXT        NOT NULL,
    status              TEXT        NOT NULL DEFAULT 'pending'
                                    CHECK (status IN ('pending', 'in_progress', 'succeeded', 'failed', 'exhausted', 'canceled')),
    payload_ciphertext  TEXT        NOT NULL,
    signature_ciphertext TEXT,
    attempt_count       INTEGER     NOT NULL DEFAULT 0,
    next_attempt_at     TIMESTAMPTZ,
    last_error_code     TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    delivered_at        TIMESTAMPTZ
);

CREATE UNIQUE INDEX merchant_webhook_deliveries_endpoint_event_idx
    ON merchant_webhook_deliveries (webhook_endpoint_id, event_id);
CREATE INDEX merchant_webhook_deliveries_merchant_created_idx
    ON merchant_webhook_deliveries (merchant_id, created_at DESC);
CREATE INDEX merchant_webhook_deliveries_status_next_attempt_idx
    ON merchant_webhook_deliveries (status, next_attempt_at);

CREATE TABLE webhook_delivery_attempts (
    id               UUID        PRIMARY KEY,
    delivery_id      UUID        NOT NULL REFERENCES merchant_webhook_deliveries (id) ON DELETE CASCADE,
    attempt_number   INTEGER     NOT NULL,
    status           TEXT        NOT NULL
                                 CHECK (status IN ('succeeded', 'failed', 'timeout')),
    response_status  INTEGER,
    response_body_ciphertext TEXT,
    error_code       TEXT,
    duration_ms      INTEGER,
    attempted_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX webhook_delivery_attempts_delivery_attempt_idx
    ON webhook_delivery_attempts (delivery_id, attempt_number);
CREATE INDEX webhook_delivery_attempts_delivery_id_idx
    ON webhook_delivery_attempts (delivery_id);
