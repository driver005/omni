-- Control-plane schema.
--
-- Every payload column is ciphertext: names end in `_ciphertext` and the schema graph
-- normalizes them to `encrypted = true`. There are no plaintext payload columns.
-- Routing metadata (ids, status, task_type, node_id, key ids, timestamps) is plaintext
-- by design.
--
-- The outbox table is created in 0002_outbox.sql.

CREATE TABLE clients (
    id          UUID        PRIMARY KEY,
    name        TEXT        NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE api_keys (
    id          UUID        PRIMARY KEY,
    client_id   UUID        NOT NULL REFERENCES clients (id) ON DELETE CASCADE,
    key_hash    TEXT        NOT NULL,
    label       TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at  TIMESTAMPTZ
);

CREATE UNIQUE INDEX api_keys_key_hash_idx ON api_keys (key_hash);
CREATE INDEX api_keys_client_id_idx ON api_keys (client_id);

CREATE TABLE key_bundles (
    key_id            TEXT        PRIMARY KEY,
    client_id         UUID        REFERENCES clients (id) ON DELETE SET NULL,
    identity_key      TEXT        NOT NULL,
    signed_prekey     TEXT        NOT NULL,
    prekey_signature  TEXT        NOT NULL,
    one_time_prekey   TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX key_bundles_client_id_idx ON key_bundles (client_id);

CREATE TABLE messages (
    id                 UUID        PRIMARY KEY,
    recipient_key_id   TEXT        NOT NULL,
    model              TEXT        NOT NULL,
    payload_ciphertext TEXT        NOT NULL,
    attempt            INTEGER     NOT NULL DEFAULT 0,
    lease_until        TIMESTAMPTZ,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    delivered_at       TIMESTAMPTZ,
    acked_at           TIMESTAMPTZ
);

CREATE INDEX messages_recipient_key_id_idx ON messages (recipient_key_id);
CREATE INDEX messages_lease_until_idx ON messages (lease_until);

CREATE TABLE workflows (
    id                    UUID        PRIMARY KEY,
    name                  TEXT        NOT NULL,
    version               INTEGER     NOT NULL,
    definition_ciphertext TEXT        NOT NULL,
    definition_key_id     TEXT,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX workflows_name_version_idx ON workflows (name, version);

CREATE TABLE workflow_executions (
    id               UUID        PRIMARY KEY,
    workflow_id      UUID        NOT NULL REFERENCES workflows (id) ON DELETE CASCADE,
    status           TEXT        NOT NULL,
    input_ciphertext TEXT,
    input_key_id     TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at      TIMESTAMPTZ
);

CREATE INDEX workflow_executions_workflow_id_idx ON workflow_executions (workflow_id);
CREATE INDEX workflow_executions_status_idx ON workflow_executions (status);

CREATE TABLE task_instances (
    id                    UUID        PRIMARY KEY,
    workflow_id           UUID        NOT NULL REFERENCES workflows (id) ON DELETE CASCADE,
    workflow_execution_id UUID        NOT NULL REFERENCES workflow_executions (id) ON DELETE CASCADE,
    node_id               TEXT        NOT NULL,
    task_type             TEXT        NOT NULL,
    status                TEXT        NOT NULL,
    attempt               INTEGER     NOT NULL DEFAULT 0,
    max_attempts          INTEGER     NOT NULL DEFAULT 3,
    input_ciphertext      TEXT        NOT NULL,
    input_key_id          TEXT        NOT NULL,
    output_ciphertext     TEXT,
    output_key_id         TEXT,
    control_token         JSONB,
    lease_until           TIMESTAMPTZ,
    worker_id             TEXT,
    error_code            TEXT,
    available_at          TIMESTAMPTZ,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX task_instances_task_type_status_idx ON task_instances (task_type, status);
CREATE INDEX task_instances_status_lease_until_idx ON task_instances (status, lease_until);
CREATE INDEX task_instances_workflow_execution_id_idx ON task_instances (workflow_execution_id);
CREATE INDEX task_instances_workflow_id_idx ON task_instances (workflow_id);

CREATE TABLE edges (
    id           UUID        PRIMARY KEY,
    workflow_id  UUID        NOT NULL REFERENCES workflows (id) ON DELETE CASCADE,
    from_node    TEXT        NOT NULL,
    to_node      TEXT        NOT NULL,
    branch_index INTEGER,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX edges_workflow_id_idx ON edges (workflow_id);

CREATE TABLE join_children (
    id             UUID        PRIMARY KEY,
    execution_id   UUID        NOT NULL REFERENCES workflow_executions (id) ON DELETE CASCADE,
    node_id        TEXT        NOT NULL,
    child_node_id  TEXT        NOT NULL,
    status         TEXT        NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX join_children_execution_node_idx ON join_children (execution_id, node_id);

CREATE TABLE decisions (
    id                  UUID        PRIMARY KEY,
    execution_id        UUID        NOT NULL REFERENCES workflow_executions (id) ON DELETE CASCADE,
    node_id             TEXT        NOT NULL,
    decision_ciphertext TEXT        NOT NULL,
    decision_key_id     TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX decisions_execution_id_idx ON decisions (execution_id);
