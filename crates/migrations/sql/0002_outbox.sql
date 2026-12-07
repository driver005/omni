-- Transactional outbox.
--
-- Rows are written in the same transaction as the state change they announce, then
-- drained by the outbox relay. Payloads stay ciphertext end to end.

CREATE TABLE outbox (
    id                 UUID        PRIMARY KEY,
    topic              TEXT        NOT NULL,
    payload_ciphertext TEXT        NOT NULL,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    dispatched_at      TIMESTAMPTZ
);

CREATE INDEX outbox_dispatched_at_idx ON outbox (dispatched_at);
CREATE INDEX outbox_topic_idx ON outbox (topic);
