-- Routing and connector registry.
--
-- Blind-server rule: everything in this file is routing metadata and is readable by
-- the server except `action_ciphertext`, `constraints_ciphertext`, condition
-- `value_ciphertext` and `supported_currencies_ciphertext`, which may encode merchant
-- policy or transaction constraints. No transaction amount or currency is stored
-- here in plaintext.
--
-- `connector_registry.connector_name` is the task-type namespace: it matches the
-- `task_type` prefix used to dispatch connector work (`stripe`, `adyen`, ...).
--
-- Status lists:
--   connector_registry.status       active | beta | deprecated | disabled
--   connector_capabilities.operation authorize | capture | void | refund | payout | mandate | dispute
--   routing_rules.status            active | draft | disabled
--   routing_rules.strategy          priority | weighted | volume_split | failover | rule_based
--   routing_rule_conditions.operator eq | ne | gt | gte | lt | lte | in | not_in | exists

CREATE TABLE connector_registry (
    id                UUID        PRIMARY KEY,
    connector_name    TEXT        NOT NULL,
    display_name      TEXT        NOT NULL,
    status            TEXT        NOT NULL DEFAULT 'active'
                                  CHECK (status IN ('active', 'beta', 'deprecated', 'disabled')),
    api_version       TEXT,
    supports_authorize BOOLEAN    NOT NULL DEFAULT false,
    supports_capture   BOOLEAN    NOT NULL DEFAULT false,
    supports_void      BOOLEAN    NOT NULL DEFAULT false,
    supports_refund    BOOLEAN    NOT NULL DEFAULT false,
    supports_payout    BOOLEAN    NOT NULL DEFAULT false,
    supports_mandate   BOOLEAN    NOT NULL DEFAULT false,
    supports_dispute   BOOLEAN    NOT NULL DEFAULT false,
    metadata_ciphertext TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX connector_registry_connector_name_idx
    ON connector_registry (connector_name);
CREATE INDEX connector_registry_status_idx ON connector_registry (status);

-- Per-operation, per-method capability matrix. `supported` duplicates the registry
-- boolean at a finer grain so routable combinations can be queried directly.
CREATE TABLE connector_capabilities (
    id                    UUID        PRIMARY KEY,
    connector_registry_id UUID        NOT NULL REFERENCES connector_registry (id) ON DELETE CASCADE,
    operation             TEXT        NOT NULL
                                      CHECK (operation IN ('authorize', 'capture', 'void', 'refund', 'payout', 'mandate', 'dispute')),
    payment_method        TEXT        NOT NULL,
    supported             BOOLEAN     NOT NULL DEFAULT false,
    supported_currencies_ciphertext TEXT,
    constraints_ciphertext TEXT,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX connector_capabilities_unique_idx
    ON connector_capabilities (connector_registry_id, operation, payment_method);
CREATE INDEX connector_capabilities_operation_idx
    ON connector_capabilities (operation, supported);

CREATE TABLE routing_rules (
    id                  UUID        PRIMARY KEY,
    merchant_id         UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    merchant_account_id UUID        REFERENCES merchant_accounts (id) ON DELETE SET NULL,
    name                TEXT        NOT NULL,
    priority            INTEGER     NOT NULL DEFAULT 0,
    status              TEXT        NOT NULL DEFAULT 'draft'
                                    CHECK (status IN ('active', 'draft', 'disabled')),
    strategy            TEXT        NOT NULL DEFAULT 'rule_based'
                                    CHECK (strategy IN ('priority', 'weighted', 'volume_split', 'failover', 'rule_based')),
    action_ciphertext   TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX routing_rules_merchant_name_idx ON routing_rules (merchant_id, name);
CREATE INDEX routing_rules_merchant_priority_idx
    ON routing_rules (merchant_id, status, priority);

-- Predicates for a rule. `field` names a routing dimension (amount, currency,
-- card_bin, country, ...) and is plaintext metadata; the compared value is
-- ciphertext because it may reveal transaction characteristics.
CREATE TABLE routing_rule_conditions (
    id              UUID        PRIMARY KEY,
    routing_rule_id UUID        NOT NULL REFERENCES routing_rules (id) ON DELETE CASCADE,
    field           TEXT        NOT NULL,
    operator        TEXT        NOT NULL
                                CHECK (operator IN ('eq', 'ne', 'gt', 'gte', 'lt', 'lte', 'in', 'not_in', 'exists')),
    value_ciphertext TEXT       NOT NULL,
    sort_order      INTEGER     NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX routing_rule_conditions_rule_order_idx
    ON routing_rule_conditions (routing_rule_id, sort_order);

-- Split weights for weighted / volume_split / failover rules. Foreign key to
-- connector_accounts is added in 0180_connectors.sql.
CREATE TABLE routing_split_weights (
    id                   UUID        PRIMARY KEY,
    routing_rule_id      UUID        NOT NULL REFERENCES routing_rules (id) ON DELETE CASCADE,
    connector_account_id UUID        NOT NULL,
    weight               INTEGER     NOT NULL CHECK (weight > 0),
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX routing_split_weights_rule_account_idx
    ON routing_split_weights (routing_rule_id, connector_account_id);
CREATE INDEX routing_split_weights_account_idx
    ON routing_split_weights (connector_account_id);
