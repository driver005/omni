-- Mandate (recurring / stored-credential) domain.
--
-- Blind-server rule: the server reads ids, status, mandate type, connector,
-- provider reference, interval unit/count and timestamps. Amounts, currencies and
-- mandate text are ciphertext only.
--
-- Status lists:
--   mandates.status         pending | active | paused | revoked | expired | failed
--   mandates.mandate_type   single_use | multi_use | recurring | subscription
--   mandates.interval_unit  day | week | month | year
--   mandate_payments.status scheduled | processing | succeeded | failed | skipped
--
-- `connector_account_id` is constrained in 0180_connectors.sql.

CREATE TABLE mandates (
    id                  UUID        PRIMARY KEY,
    merchant_id         UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    customer_id         UUID        NOT NULL REFERENCES customers (id) ON DELETE CASCADE,
    payment_method_id   UUID        REFERENCES payment_methods (id) ON DELETE SET NULL,
    connector           TEXT        NOT NULL,
    connector_account_id UUID,
    provider_reference  TEXT,
    status              TEXT        NOT NULL DEFAULT 'pending'
                                    CHECK (status IN ('pending', 'active', 'paused', 'revoked', 'expired', 'failed')),
    mandate_type        TEXT        NOT NULL DEFAULT 'multi_use'
                                    CHECK (mandate_type IN ('single_use', 'multi_use', 'recurring', 'subscription')),
    interval_unit       TEXT        CHECK (interval_unit IN ('day', 'week', 'month', 'year')),
    interval_count      INTEGER     CHECK (interval_count IS NULL OR interval_count > 0),
    amount_ciphertext   TEXT,
    max_amount_ciphertext TEXT,
    currency_ciphertext TEXT        NOT NULL,
    details_ciphertext  TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    start_at            TIMESTAMPTZ,
    next_charge_at      TIMESTAMPTZ,
    expires_at          TIMESTAMPTZ,
    revoked_at          TIMESTAMPTZ
);

CREATE UNIQUE INDEX mandates_provider_reference_idx
    ON mandates (connector, provider_reference)
    WHERE provider_reference IS NOT NULL;
CREATE INDEX mandates_customer_id_idx ON mandates (customer_id);
CREATE INDEX mandates_merchant_status_idx ON mandates (merchant_id, status);
CREATE INDEX mandates_next_charge_idx ON mandates (next_charge_at)
    WHERE status = 'active';

CREATE TABLE mandate_payments (
    id                UUID        PRIMARY KEY,
    mandate_id        UUID        NOT NULL REFERENCES mandates (id) ON DELETE CASCADE,
    payment_intent_id UUID        REFERENCES payment_intents (id) ON DELETE SET NULL,
    payment_attempt_id UUID       REFERENCES payment_attempts (id) ON DELETE SET NULL,
    status            TEXT        NOT NULL DEFAULT 'scheduled'
                                  CHECK (status IN ('scheduled', 'processing', 'succeeded', 'failed', 'skipped')),
    scheduled_for     TIMESTAMPTZ NOT NULL,
    processed_at      TIMESTAMPTZ,
    amount_ciphertext TEXT        NOT NULL,
    currency_ciphertext TEXT      NOT NULL,
    error_code        TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX mandate_payments_mandate_schedule_idx
    ON mandate_payments (mandate_id, scheduled_for);
CREATE INDEX mandate_payments_mandate_id_idx ON mandate_payments (mandate_id);
CREATE INDEX mandate_payments_status_schedule_idx
    ON mandate_payments (status, scheduled_for);
