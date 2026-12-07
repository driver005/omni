-- Durable execution history.
--
-- Append-only log per execution. Replaying the events reconstructs the execution state, so a
-- crashed engine can resume without a snapshot. Payloads stay ciphertext or non-sensitive
-- metadata; nothing here is inspected for routing.

CREATE TABLE execution_events (
    id           UUID        PRIMARY KEY,
    execution_id UUID        NOT NULL,
    sequence     BIGINT      NOT NULL CHECK (sequence > 0),
    kind         TEXT        NOT NULL,
    payload      JSONB       NOT NULL DEFAULT '{}'::jsonb,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (execution_id, sequence)
);

CREATE INDEX execution_events_execution_idx
    ON execution_events (execution_id, sequence);
