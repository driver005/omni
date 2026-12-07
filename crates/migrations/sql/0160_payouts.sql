-- Payout domain.
--
-- Blind-server rule: the server reads ids, status, payout type, connector,
-- provider reference, attempt index, error code and timestamps. Amounts,
-- currencies, payout destination details (IBAN/account/card) and descriptions are
-- ciphertext only.
--
-- Status lists:
--   payout_profiles.status  active | disabled
--   payouts.status          requires_confirmation | requires_payout_method |
--                           processing | pending | succeeded | failed | canceled | reversed
--   payouts.payout_type     bank_transfer | card | wallet
--   payout_attempts.status  started | pending | succeeded | failed | reversed
--
-- `connector_account_id` is constrained in 0180_connectors.sql.

CREATE TABLE payout_profiles (
    id                UUID        PRIMARY KEY,
    merchant_id       UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    name              TEXT        NOT NULL,
    status            TEXT        NOT NULL DEFAULT 'active'
                                  CHECK (status IN ('active', 'disabled')),
    config_ciphertext TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX payout_profiles_merchant_name_idx ON payout_profiles (merchant_id, name);
CREATE INDEX payout_profiles_merchant_id_idx ON payout_profiles (merchant_id);

CREATE TABLE payouts (
    id                UUID        PRIMARY KEY,
    merchant_id       UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    payout_profile_id UUID        REFERENCES payout_profiles (id) ON DELETE SET NULL,
    customer_id       UUID        REFERENCES customers (id) ON DELETE SET NULL,
    status            TEXT        NOT NULL DEFAULT 'requires_confirmation'
                                  CHECK (status IN (
                                      'requires_confirmation',
                                      'requires_payout_method',
                                      'processing',
                                      'pending',
                                      'succeeded',
                                      'failed',
                                      'canceled',
                                      'reversed'
                                  )),
    payout_type       TEXT        NOT NULL DEFAULT 'bank_transfer'
                                  CHECK (payout_type IN ('bank_transfer', 'card', 'wallet')),
    amount_ciphertext TEXT        NOT NULL,
    currency_ciphertext TEXT      NOT NULL,
    destination_ciphertext TEXT,
    description_ciphertext TEXT,
    metadata_ciphertext TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    arrived_at        TIMESTAMPTZ,
    canceled_at       TIMESTAMPTZ
);

CREATE INDEX payouts_merchant_created_idx ON payouts (merchant_id, created_at DESC);
CREATE INDEX payouts_status_created_idx ON payouts (status, created_at DESC);
CREATE INDEX payouts_customer_id_idx ON payouts (customer_id);

CREATE TABLE payout_attempts (
    id                   UUID        PRIMARY KEY,
    payout_id            UUID        NOT NULL REFERENCES payouts (id) ON DELETE CASCADE,
    connector            TEXT        NOT NULL,
    connector_account_id UUID,
    attempt_index        INTEGER     NOT NULL,
    status               TEXT        NOT NULL DEFAULT 'started'
                                     CHECK (status IN ('started', 'pending', 'succeeded', 'failed', 'reversed')),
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

CREATE UNIQUE INDEX payout_attempts_payout_attempt_idx
    ON payout_attempts (payout_id, attempt_index);
CREATE UNIQUE INDEX payout_attempts_provider_reference_idx
    ON payout_attempts (connector, provider_reference)
    WHERE provider_reference IS NOT NULL;
CREATE INDEX payout_attempts_payout_id_idx ON payout_attempts (payout_id);
CREATE INDEX payout_attempts_connector_status_idx
    ON payout_attempts (connector, status);
