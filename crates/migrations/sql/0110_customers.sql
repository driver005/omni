-- Customer and payment-method vault.
--
-- Blind-server rule: the server may read ids, `customer_ref`, method type, status,
-- non-reversible fingerprints and timestamps. Names, emails, phone numbers,
-- addresses, PAN/BIN/last4/expiry and bank details never leave `*_ciphertext`.
-- `fingerprint` is a keyed HMAC (not reversible, not a PAN) used to dedupe methods.
--
-- Status lists:
--   customers.status              active | redacted | deleted
--   payment_methods.status        active | inactive | expired | revoked
--   payment_method_tokens.status  active | consumed | revoked | expired

CREATE TABLE customers (
    id               UUID        PRIMARY KEY,
    merchant_id      UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    customer_ref     TEXT        NOT NULL,
    status           TEXT        NOT NULL DEFAULT 'active'
                                 CHECK (status IN ('active', 'redacted', 'deleted')),
    profile_ciphertext TEXT      NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at       TIMESTAMPTZ
);

CREATE UNIQUE INDEX customers_merchant_ref_idx ON customers (merchant_id, customer_ref);
CREATE INDEX customers_merchant_id_idx ON customers (merchant_id);
CREATE INDEX customers_status_idx ON customers (status);

-- Arbitrary merchant metadata for a customer. Key names are routing metadata; the
-- values may contain PII, so values are ciphertext.
CREATE TABLE customer_metadata (
    id              UUID        PRIMARY KEY,
    customer_id     UUID        NOT NULL REFERENCES customers (id) ON DELETE CASCADE,
    meta_key        TEXT        NOT NULL,
    value_ciphertext TEXT       NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX customer_metadata_customer_key_idx
    ON customer_metadata (customer_id, meta_key);
CREATE INDEX customer_metadata_customer_id_idx ON customer_metadata (customer_id);

-- Stored payment method. All card/bank payloads live in one ciphertext blob so the
-- schema has no PAN, BIN, last4, expiry or holder-name column at all.
CREATE TABLE payment_methods (
    id                    UUID        PRIMARY KEY,
    merchant_id           UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    customer_id           UUID        NOT NULL REFERENCES customers (id) ON DELETE CASCADE,
    method_type           TEXT        NOT NULL
                                      CHECK (method_type IN ('card', 'bank_transfer', 'wallet', 'pay_later', 'mandate')),
    status                TEXT        NOT NULL DEFAULT 'active'
                                      CHECK (status IN ('active', 'inactive', 'expired', 'revoked')),
    fingerprint           TEXT        NOT NULL,
    card_ciphertext       TEXT,
    billing_details_ciphertext TEXT,
    metadata_ciphertext   TEXT,
    is_default            BOOLEAN     NOT NULL DEFAULT false,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_used_at          TIMESTAMPTZ
);

CREATE UNIQUE INDEX payment_methods_customer_fingerprint_idx
    ON payment_methods (customer_id, fingerprint);
CREATE INDEX payment_methods_customer_id_idx ON payment_methods (customer_id);
CREATE INDEX payment_methods_merchant_status_idx ON payment_methods (merchant_id, status);
CREATE UNIQUE INDEX payment_methods_default_idx
    ON payment_methods (customer_id) WHERE is_default;

-- Vaulted single/multi-use token issued to a client. Only the token hash and a
-- non-secret prefix are stored; the bearer value is never persisted.
CREATE TABLE payment_method_tokens (
    id                UUID        PRIMARY KEY,
    payment_method_id UUID        NOT NULL REFERENCES payment_methods (id) ON DELETE CASCADE,
    token_hash        TEXT        NOT NULL,
    token_prefix      TEXT        NOT NULL,
    token_type        TEXT        NOT NULL DEFAULT 'single_use'
                                  CHECK (token_type IN ('single_use', 'multi_use')),
    status            TEXT        NOT NULL DEFAULT 'active'
                                  CHECK (status IN ('active', 'consumed', 'revoked', 'expired')),
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at        TIMESTAMPTZ,
    consumed_at       TIMESTAMPTZ,
    revoked_at        TIMESTAMPTZ
);

CREATE UNIQUE INDEX payment_method_tokens_token_hash_idx ON payment_method_tokens (token_hash);
CREATE INDEX payment_method_tokens_method_id_idx ON payment_method_tokens (payment_method_id);
CREATE INDEX payment_method_tokens_status_expires_idx ON payment_method_tokens (status, expires_at);
