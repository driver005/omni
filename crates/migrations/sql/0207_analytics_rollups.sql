-- Analytics replica: daily event counters per merchant.
--
-- Counters are derived from lifecycle status only. Amounts, destinations and payloads stay sealed,
-- so an aggregate can never reveal payment data.

CREATE TABLE analytics_daily_rollups (
    day         DATE        NOT NULL,
    merchant_id UUID        NOT NULL REFERENCES merchants (id) ON DELETE CASCADE,
    metric      TEXT        NOT NULL,
    event_count BIGINT      NOT NULL DEFAULT 0 CHECK (event_count >= 0),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (day, merchant_id, metric)
);

CREATE INDEX analytics_daily_rollups_metric_idx ON analytics_daily_rollups (metric);
