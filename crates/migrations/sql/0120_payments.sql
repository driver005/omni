-- Payment intent / attempt domain.
--
-- Blind-server rule: the server reads ids, status, capture/confirmation method,
-- connector namespace, provider references, attempt indexes, error codes, latency
-- and timestamps. It cannot read amounts, currencies, descriptions, statement
-- descriptors, request/response payloads or error messages: all are ciphertext.
-- There is deliberately no plaintext `amount` or `currency` column, and no card
-- column of any kind in this file.
--
-- `connector_account_id` is a forward reference to `connector_accounts` (0180);
-- the FK is added in that migration so this file stays order-independent.
--
-- Status lists:
--   payment_intents.status         requires_payment_method | requires_confirmation |
--                                  requires_customer_action | processing |
--                                  requires_capture | succeeded | canceled | failed
--   payment_attempts.status        started | authentication_pending | authorized |
--                                  pending_capture | captured | voided | failed |
--                                  refunded | partially_refunded
--   payment_attempt_events.event_type  created | authorized | capture_requested |
--                                  captured | void_requested | voided |
--                                  authentication_redirect | webhook_received | failed
--   idempotency_keys.status        in_progress | completed | failed

CREATE TABLE payment_intents (
    id                       UUID        PRIMARY KEY,
    merchant_id              UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    merchant_account_id      UUID        REFERENCES merchant_accounts (id) ON DELETE SET NULL,
    customer_id              UUID        REFERENCES customers (id) ON DELETE SET NULL,
    payment_method_id        UUID        REFERENCES payment_methods (id) ON DELETE SET NULL,
    status                   TEXT        NOT NULL DEFAULT 'requires_payment_method'
                                         CHECK (status IN (
                                             'requires_payment_method',
                                             'requires_confirmation',
                                             'requires_customer_action',
                                             'processing',
                                             'requires_capture',
                                             'succeeded',
                                             'canceled',
                                             'failed'
                                         )),
    capture_method           TEXT        NOT NULL DEFAULT 'automatic'
                                         CHECK (capture_method IN ('automatic', 'manual', 'automatic_async')),
    confirmation_method      TEXT        NOT NULL DEFAULT 'automatic'
                                         CHECK (confirmation_method IN ('automatic', 'manual')),
    client_secret_hash       TEXT        NOT NULL,
    amount_ciphertext        TEXT        NOT NULL,
    currency_ciphertext      TEXT        NOT NULL,
    description_ciphertext   TEXT,
    statement_descriptor_ciphertext TEXT,
    metadata_ciphertext      TEXT,
    status_reason_code       TEXT,
    attempt_count            INTEGER     NOT NULL DEFAULT 0,
    created_at               TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at               TIMESTAMPTZ NOT NULL DEFAULT now(),
    confirmed_at             TIMESTAMPTZ,
    canceled_at              TIMESTAMPTZ,
    expires_at               TIMESTAMPTZ
);

CREATE UNIQUE INDEX payment_intents_client_secret_hash_idx
    ON payment_intents (client_secret_hash);
CREATE INDEX payment_intents_merchant_created_idx
    ON payment_intents (merchant_id, created_at DESC);
CREATE INDEX payment_intents_customer_id_idx ON payment_intents (customer_id);
CREATE INDEX payment_intents_status_created_idx
    ON payment_intents (status, created_at DESC);

-- One row per connector call. `provider_reference` is the connector's transaction
-- id (opaque routing metadata, safe for the server to read and index).
CREATE TABLE payment_attempts (
    id                   UUID        PRIMARY KEY,
    payment_intent_id    UUID        NOT NULL REFERENCES payment_intents (id) ON DELETE CASCADE,
    merchant_id          UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    connector            TEXT        NOT NULL,
    connector_account_id UUID,
    attempt_index        INTEGER     NOT NULL,
    status               TEXT        NOT NULL DEFAULT 'started'
                                     CHECK (status IN (
                                         'started',
                                         'authentication_pending',
                                         'authorized',
                                         'pending_capture',
                                         'captured',
                                         'voided',
                                         'failed',
                                         'refunded',
                                         'partially_refunded'
                                     )),
    provider_reference   TEXT,
    amount_ciphertext    TEXT        NOT NULL,
    currency_ciphertext  TEXT        NOT NULL,
    request_ciphertext   TEXT,
    response_ciphertext  TEXT,
    error_code           TEXT,
    error_message_ciphertext TEXT,
    latency_ms           INTEGER,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    authorized_at        TIMESTAMPTZ,
    captured_at          TIMESTAMPTZ,
    voided_at            TIMESTAMPTZ
);

CREATE UNIQUE INDEX payment_attempts_intent_attempt_idx
    ON payment_attempts (payment_intent_id, attempt_index);
CREATE UNIQUE INDEX payment_attempts_provider_reference_idx
    ON payment_attempts (connector, provider_reference)
    WHERE provider_reference IS NOT NULL;
CREATE INDEX payment_attempts_intent_id_idx ON payment_attempts (payment_intent_id);
CREATE INDEX payment_attempts_connector_status_idx
    ON payment_attempts (connector, status, created_at DESC);

-- Append-only state transition log for an attempt.
CREATE TABLE payment_attempt_events (
    id                UUID        PRIMARY KEY,
    payment_attempt_id UUID       NOT NULL REFERENCES payment_attempts (id) ON DELETE CASCADE,
    event_type        TEXT        NOT NULL
                                  CHECK (event_type IN (
                                      'created',
                                      'authorized',
                                      'capture_requested',
                                      'captured',
                                      'void_requested',
                                      'voided',
                                      'authentication_redirect',
                                      'webhook_received',
                                      'failed'
                                  )),
    status_before     TEXT,
    status_after      TEXT,
    detail_ciphertext TEXT,
    occurred_at       TIMESTAMPTZ NOT NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX payment_attempt_events_attempt_time_idx
    ON payment_attempt_events (payment_attempt_id, occurred_at);

-- Idempotency cache for mutating API calls. The request fingerprint is a keyed
-- hash; the stored response may contain PII, so it is ciphertext.
CREATE TABLE idempotency_keys (
    id                  UUID        PRIMARY KEY,
    merchant_id         UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    merchant_account_id UUID        REFERENCES merchant_accounts (id) ON DELETE SET NULL,
    operation           TEXT        NOT NULL,
    idempotency_key     TEXT        NOT NULL,
    request_fingerprint TEXT        NOT NULL,
    status              TEXT        NOT NULL DEFAULT 'in_progress'
                                    CHECK (status IN ('in_progress', 'completed', 'failed')),
    response_status     INTEGER,
    response_ciphertext TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at        TIMESTAMPTZ,
    expires_at          TIMESTAMPTZ NOT NULL
);

CREATE UNIQUE INDEX idempotency_keys_merchant_operation_key_idx
    ON idempotency_keys (merchant_id, operation, idempotency_key);
CREATE INDEX idempotency_keys_expires_at_idx ON idempotency_keys (expires_at);
CREATE INDEX idempotency_keys_status_idx ON idempotency_keys (status);
