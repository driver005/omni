-- Merchant onboarding domain.
--
-- Blind-server rule: the server may read ids, merchant/account codes, key hashes,
-- key prefixes, endpoint fingerprints, status, and timestamps. It may not read
-- merchant profile data, webhook URLs or secrets; those are `*_ciphertext` only.
--
-- `api_keys` already exists in 0001_control.sql for control-plane clients, so the
-- merchant-scoped key table is named `merchant_api_keys` to avoid a name collision.
--
-- Status lists:
--   merchants.status          active | inactive | suspended | closed
--   merchant_accounts.status  active | inactive | suspended | closed
--   merchant_api_keys.status  active | revoked | expired
--   webhook_endpoints.status  active | disabled | failing

CREATE TABLE merchants (
    id                  UUID        PRIMARY KEY,
    merchant_code       TEXT        NOT NULL,
    display_name        TEXT        NOT NULL,
    status              TEXT        NOT NULL DEFAULT 'active'
                                    CHECK (status IN ('active', 'inactive', 'suspended', 'closed')),
    profile_ciphertext  TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    closed_at           TIMESTAMPTZ
);

CREATE UNIQUE INDEX merchants_merchant_code_idx ON merchants (merchant_code);
CREATE INDEX merchants_status_idx ON merchants (status);

-- Merchant account (Hyperswitch "merchant account"), the scoping unit for keys,
-- connectors and configuration. config lives encrypted.
CREATE TABLE merchant_accounts (
    id                  UUID        PRIMARY KEY,
    merchant_id         UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    account_code        TEXT        NOT NULL,
    account_type        TEXT        NOT NULL DEFAULT 'standard'
                                    CHECK (account_type IN ('standard', 'platform', 'connected')),
    status              TEXT        NOT NULL DEFAULT 'active'
                                    CHECK (status IN ('active', 'inactive', 'suspended', 'closed')),
    settings_ciphertext TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX merchant_accounts_merchant_code_idx
    ON merchant_accounts (merchant_id, account_code);
CREATE INDEX merchant_accounts_merchant_id_idx ON merchant_accounts (merchant_id);

-- API keys. Only a keyed hash and a non-secret prefix are stored; the raw key is
-- returned once at creation and never persisted. `key_prefix` is safe to log.
CREATE TABLE merchant_api_keys (
    id                  UUID        PRIMARY KEY,
    merchant_id         UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    merchant_account_id UUID        REFERENCES merchant_accounts (id) ON DELETE SET NULL,
    key_hash            TEXT        NOT NULL,
    key_prefix          TEXT        NOT NULL,
    label               TEXT,
    scopes              TEXT[]      NOT NULL DEFAULT '{}',
    status              TEXT        NOT NULL DEFAULT 'active'
                                    CHECK (status IN ('active', 'revoked', 'expired')),
    expires_at          TIMESTAMPTZ,
    last_used_at        TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at          TIMESTAMPTZ
);

CREATE UNIQUE INDEX merchant_api_keys_key_hash_idx ON merchant_api_keys (key_hash);
CREATE INDEX merchant_api_keys_merchant_id_idx ON merchant_api_keys (merchant_id);
CREATE INDEX merchant_api_keys_account_id_idx ON merchant_api_keys (merchant_account_id);
CREATE INDEX merchant_api_keys_status_expires_idx ON merchant_api_keys (status, expires_at);

-- Webhook endpoints. The URL and signing secret are ciphertext because URLs can
-- carry credentials or personal data. `endpoint_fingerprint` is a keyed hash of
-- the canonical URL, used for dedupe without revealing it.
CREATE TABLE webhook_endpoints (
    id                   UUID        PRIMARY KEY,
    merchant_id          UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    merchant_account_id  UUID        REFERENCES merchant_accounts (id) ON DELETE SET NULL,
    endpoint_fingerprint TEXT        NOT NULL,
    url_ciphertext       TEXT        NOT NULL,
    secret_ciphertext    TEXT        NOT NULL,
    api_version          TEXT,
    event_types          TEXT[]      NOT NULL DEFAULT '{}',
    status               TEXT        NOT NULL DEFAULT 'active'
                                     CHECK (status IN ('active', 'disabled', 'failing')),
    description_ciphertext TEXT,
    last_success_at      TIMESTAMPTZ,
    last_failure_at      TIMESTAMPTZ,
    disabled_at          TIMESTAMPTZ,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX webhook_endpoints_merchant_fingerprint_idx
    ON webhook_endpoints (merchant_id, endpoint_fingerprint);
CREATE INDEX webhook_endpoints_merchant_id_idx ON webhook_endpoints (merchant_id);
CREATE INDEX webhook_endpoints_status_idx ON webhook_endpoints (status);
