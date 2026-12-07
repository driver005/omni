-- Dispute / chargeback domain.
--
-- Blind-server rule: the server reads ids, status, dispute type, network reason
-- code, connector, provider reference, due dates and timestamps. Amounts,
-- currencies, narrative text and evidence documents are ciphertext only.
--
-- Status lists:
--   disputes.status         opened | under_review | challenged | won | lost | accepted | expired
--   disputes.dispute_type   chargeback | fraudulent | product_not_received |
--                           product_unacceptable | duplicate | subscription_canceled |
--                           unrecognized | credit_not_processed | other
--   dispute_evidence.status draft | submitted | accepted | rejected
--   dispute_events.event_type opened | evidence_submitted | evidence_accepted |
--                           evidence_rejected | challenged | won | lost | accepted | expired
--
-- `connector_account_id` is constrained in 0180_connectors.sql.

CREATE TABLE disputes (
    id                   UUID        PRIMARY KEY,
    merchant_id          UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    payment_intent_id    UUID        NOT NULL REFERENCES payment_intents (id) ON DELETE CASCADE,
    payment_attempt_id   UUID        REFERENCES payment_attempts (id) ON DELETE SET NULL,
    connector            TEXT        NOT NULL,
    connector_account_id UUID,
    provider_reference   TEXT,
    status               TEXT        NOT NULL DEFAULT 'opened'
                                     CHECK (status IN ('opened', 'under_review', 'challenged', 'won', 'lost', 'accepted', 'expired')),
    dispute_type         TEXT        NOT NULL DEFAULT 'other'
                                     CHECK (dispute_type IN (
                                         'chargeback',
                                         'fraudulent',
                                         'product_not_received',
                                         'product_unacceptable',
                                         'duplicate',
                                         'subscription_canceled',
                                         'unrecognized',
                                         'credit_not_processed',
                                         'other'
                                     )),
    reason_code          TEXT,
    amount_ciphertext    TEXT        NOT NULL,
    currency_ciphertext  TEXT        NOT NULL,
    fee_ciphertext       TEXT,
    details_ciphertext   TEXT,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    due_by               TIMESTAMPTZ,
    resolved_at          TIMESTAMPTZ
);

CREATE UNIQUE INDEX disputes_provider_reference_idx
    ON disputes (connector, provider_reference)
    WHERE provider_reference IS NOT NULL;
CREATE INDEX disputes_payment_intent_id_idx ON disputes (payment_intent_id);
CREATE INDEX disputes_merchant_status_idx ON disputes (merchant_id, status);
CREATE INDEX disputes_due_by_idx ON disputes (due_by)
    WHERE resolved_at IS NULL;

-- One evidence package per dispute. The package (documents, URLs, narrative) is a
-- single ciphertext blob; nothing about its contents is queryable.
CREATE TABLE dispute_evidence (
    id                UUID        PRIMARY KEY,
    dispute_id        UUID        NOT NULL REFERENCES disputes (id) ON DELETE CASCADE,
    status            TEXT        NOT NULL DEFAULT 'draft'
                                  CHECK (status IN ('draft', 'submitted', 'accepted', 'rejected')),
    evidence_ciphertext TEXT      NOT NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    submitted_at      TIMESTAMPTZ
);

CREATE UNIQUE INDEX dispute_evidence_dispute_id_idx ON dispute_evidence (dispute_id);
CREATE INDEX dispute_evidence_status_idx ON dispute_evidence (status);

CREATE TABLE dispute_events (
    id                UUID        PRIMARY KEY,
    dispute_id        UUID        NOT NULL REFERENCES disputes (id) ON DELETE CASCADE,
    event_type        TEXT        NOT NULL
                                  CHECK (event_type IN (
                                      'opened',
                                      'evidence_submitted',
                                      'evidence_accepted',
                                      'evidence_rejected',
                                      'challenged',
                                      'won',
                                      'lost',
                                      'accepted',
                                      'expired'
                                  )),
    detail_ciphertext TEXT,
    occurred_at       TIMESTAMPTZ NOT NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX dispute_events_dispute_time_idx ON dispute_events (dispute_id, occurred_at);
