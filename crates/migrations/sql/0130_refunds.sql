-- Refund domain.
--
-- Blind-server rule: the server reads ids, status, connector, provider reference,
-- attempt index, error code and timestamps. Amounts, currencies and free-text
-- reasons are ciphertext only.
--
-- Status lists:
--   refunds.status          pending | requires_action | succeeded | failed | canceled
--   refund_attempts.status  started | pending | succeeded | failed
--
-- `connector_account_id` is constrained in 0180_connectors.sql.

CREATE TABLE refunds (
    id                UUID        PRIMARY KEY,
    merchant_id       UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    payment_intent_id UUID        NOT NULL REFERENCES payment_intents (id) ON DELETE CASCADE,
    payment_attempt_id UUID       REFERENCES payment_attempts (id) ON DELETE SET NULL,
    status            TEXT        NOT NULL DEFAULT 'pending'
                                  CHECK (status IN ('pending', 'requires_action', 'succeeded', 'failed', 'canceled')),
    amount_ciphertext TEXT        NOT NULL,
    currency_ciphertext TEXT      NOT NULL,
    reason_ciphertext TEXT,
    metadata_ciphertext TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    succeeded_at      TIMESTAMPTZ,
    canceled_at       TIMESTAMPTZ
);

CREATE INDEX refunds_payment_intent_id_idx ON refunds (payment_intent_id);
CREATE INDEX refunds_merchant_created_idx ON refunds (merchant_id, created_at DESC);
CREATE INDEX refunds_status_created_idx ON refunds (status, created_at DESC);

CREATE TABLE refund_attempts (
    id                   UUID        PRIMARY KEY,
    refund_id            UUID        NOT NULL REFERENCES refunds (id) ON DELETE CASCADE,
    connector            TEXT        NOT NULL,
    connector_account_id UUID,
    attempt_index        INTEGER     NOT NULL,
    status               TEXT        NOT NULL DEFAULT 'started'
                                     CHECK (status IN ('started', 'pending', 'succeeded', 'failed')),
    provider_reference   TEXT,
    amount_ciphertext    TEXT        NOT NULL,
    currency_ciphertext  TEXT        NOT NULL,
    request_ciphertext   TEXT,
    response_ciphertext  TEXT,
    error_code           TEXT,
    error_message_ciphertext TEXT,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX refund_attempts_refund_attempt_idx
    ON refund_attempts (refund_id, attempt_index);
CREATE UNIQUE INDEX refund_attempts_provider_reference_idx
    ON refund_attempts (connector, provider_reference)
    WHERE provider_reference IS NOT NULL;
CREATE INDEX refund_attempts_refund_id_idx ON refund_attempts (refund_id);
CREATE INDEX refund_attempts_connector_status_idx
    ON refund_attempts (connector, status);
