-- Connector accounts, credentials and health.
--
-- Blind-server rule: the server reads ids, merchant scoping, connector namespace,
-- account name, status, environment, credential type, key id and timestamps. It
-- never reads credential material or connector configuration: both are ciphertext,
-- wrapped to `key_id`.
--
-- This migration also closes the forward references opened by earlier domains:
-- payment_attempts, refund_attempts, payout_attempts, mandates, disputes and
-- routing_split_weights point at connector_accounts.
--
-- Status lists:
--   connector_accounts.status           active | inactive | disabled
--   connector_accounts.environment      sandbox | production
--   connector_credentials_ciphertext.credential_type
--                                       api_key | key_secret | webhook_secret |
--                                       certificate | oauth_token
--   connector_health.status             healthy | degraded | unhealthy | unknown

CREATE TABLE connector_accounts (
    id                    UUID        PRIMARY KEY,
    merchant_id           UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    merchant_account_id   UUID        REFERENCES merchant_accounts (id) ON DELETE SET NULL,
    connector_registry_id UUID        NOT NULL REFERENCES connector_registry (id) ON DELETE RESTRICT,
    connector             TEXT        NOT NULL,
    name                  TEXT        NOT NULL,
    status                TEXT        NOT NULL DEFAULT 'active'
                                      CHECK (status IN ('active', 'inactive', 'disabled')),
    environment           TEXT        NOT NULL DEFAULT 'sandbox'
                                      CHECK (environment IN ('sandbox', 'production')),
    config_ciphertext     TEXT,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX connector_accounts_merchant_connector_name_idx
    ON connector_accounts (merchant_id, connector, name);
CREATE INDEX connector_accounts_merchant_id_idx ON connector_accounts (merchant_id);
CREATE INDEX connector_accounts_registry_id_idx
    ON connector_accounts (connector_registry_id);
CREATE INDEX connector_accounts_merchant_status_idx
    ON connector_accounts (merchant_id, status);

-- Encrypted credential bundles. One row per credential type per account; `key_id`
-- identifies the wrapping key so rotation can happen without touching the schema.
CREATE TABLE connector_credentials_ciphertext (
    id                   UUID        PRIMARY KEY,
    connector_account_id UUID        NOT NULL REFERENCES connector_accounts (id) ON DELETE CASCADE,
    credential_type      TEXT        NOT NULL
                                     CHECK (credential_type IN ('api_key', 'key_secret', 'webhook_secret', 'certificate', 'oauth_token')),
    key_id               TEXT        NOT NULL,
    credentials_ciphertext TEXT      NOT NULL,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    rotated_at           TIMESTAMPTZ,
    expires_at           TIMESTAMPTZ
);

CREATE UNIQUE INDEX connector_credentials_account_type_idx
    ON connector_credentials_ciphertext (connector_account_id, credential_type);
CREATE INDEX connector_credentials_expires_idx
    ON connector_credentials_ciphertext (expires_at);

-- Append-only health samples. The routing engine reads the newest row per account.
CREATE TABLE connector_health (
    id                   UUID        PRIMARY KEY,
    connector_account_id UUID        NOT NULL REFERENCES connector_accounts (id) ON DELETE CASCADE,
    status               TEXT        NOT NULL DEFAULT 'unknown'
                                     CHECK (status IN ('healthy', 'degraded', 'unhealthy', 'unknown')),
    consecutive_failures INTEGER     NOT NULL DEFAULT 0,
    success_rate_bps     INTEGER     CHECK (success_rate_bps IS NULL OR (success_rate_bps >= 0 AND success_rate_bps <= 10000)),
    latency_p95_ms       INTEGER,
    last_success_at      TIMESTAMPTZ,
    last_failure_at      TIMESTAMPTZ,
    checked_at           TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX connector_health_account_checked_idx
    ON connector_health (connector_account_id, checked_at DESC);
CREATE INDEX connector_health_status_idx ON connector_health (status);

-- Close forward references from earlier domains. History tables keep their work
-- when an account is removed (`SET NULL`); routing weights are meaningless without
-- the account (`CASCADE`).
ALTER TABLE payment_attempts
    ADD CONSTRAINT payment_attempts_connector_account_fkey
    FOREIGN KEY (connector_account_id) REFERENCES connector_accounts (id) ON DELETE SET NULL;

ALTER TABLE refund_attempts
    ADD CONSTRAINT refund_attempts_connector_account_fkey
    FOREIGN KEY (connector_account_id) REFERENCES connector_accounts (id) ON DELETE SET NULL;

ALTER TABLE payout_attempts
    ADD CONSTRAINT payout_attempts_connector_account_fkey
    FOREIGN KEY (connector_account_id) REFERENCES connector_accounts (id) ON DELETE SET NULL;

ALTER TABLE mandates
    ADD CONSTRAINT mandates_connector_account_fkey
    FOREIGN KEY (connector_account_id) REFERENCES connector_accounts (id) ON DELETE SET NULL;

ALTER TABLE disputes
    ADD CONSTRAINT disputes_connector_account_fkey
    FOREIGN KEY (connector_account_id) REFERENCES connector_accounts (id) ON DELETE SET NULL;

ALTER TABLE routing_split_weights
    ADD CONSTRAINT routing_split_weights_connector_account_fkey
    FOREIGN KEY (connector_account_id) REFERENCES connector_accounts (id) ON DELETE CASCADE;
