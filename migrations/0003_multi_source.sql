ALTER TABLE listings ADD COLUMN source TEXT NOT NULL DEFAULT 'kleinanzeigen';
ALTER TABLE searches ADD COLUMN source TEXT NOT NULL DEFAULT 'kleinanzeigen';
CREATE INDEX listings_source_idx ON listings (source);

CREATE TABLE shopify_stores (
    id               TEXT PRIMARY KEY,
    domain           TEXT NOT NULL UNIQUE,
    name             TEXT,
    enabled          INTEGER NOT NULL DEFAULT 1,
    interval_seconds INTEGER NOT NULL DEFAULT 3600,
    last_synced_at   TEXT,
    created_at       TEXT NOT NULL
);
