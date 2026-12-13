-- Initial schema for the Kleinanzeigen bot.
--
-- SQLite storage: ids are TEXT, timestamps are ISO-8601 TEXT, money is integer cents. Raw ad JSON
-- is kept for re-parsing when the upstream markup changes.

CREATE TABLE categories (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    parent_id  TEXT,
    slug       TEXT NOT NULL DEFAULT ''
);

CREATE INDEX categories_parent_idx ON categories (parent_id);

CREATE TABLE listings (
    id             TEXT PRIMARY KEY,
    title          TEXT NOT NULL,
    description    TEXT,
    url            TEXT NOT NULL,
    price_cents    INTEGER,
    currency       TEXT NOT NULL DEFAULT 'EUR',
    price_type     TEXT,
    negotiable     INTEGER NOT NULL DEFAULT 0,
    category_id    TEXT,
    category_name  TEXT,
    location_id    TEXT,
    location_name  TEXT,
    postal_code    TEXT,
    state          TEXT,
    latitude       REAL,
    longitude      REAL,
    seller_id      TEXT,
    seller_name    TEXT,
    seller_type    TEXT,
    posted_at      TEXT,
    first_seen     TEXT NOT NULL,
    last_seen      TEXT NOT NULL,
    status         TEXT NOT NULL DEFAULT 'active',
    image_count    INTEGER NOT NULL DEFAULT 0,
    views          INTEGER,
    raw_json       TEXT
);

CREATE INDEX listings_first_seen_idx ON listings (first_seen);
CREATE INDEX listings_category_idx ON listings (category_id);
CREATE INDEX listings_price_idx ON listings (price_cents);

CREATE TABLE listing_images (
    listing_id    TEXT NOT NULL REFERENCES listings (id) ON DELETE CASCADE,
    position      INTEGER NOT NULL,
    url           TEXT NOT NULL,
    thumbnail_url TEXT,
    PRIMARY KEY (listing_id, position)
);

CREATE TABLE listing_attributes (
    listing_id TEXT NOT NULL REFERENCES listings (id) ON DELETE CASCADE,
    key        TEXT NOT NULL,
    name       TEXT,
    value      TEXT,
    raw_value  TEXT,
    unit       TEXT,
    PRIMARY KEY (listing_id, key)
);

CREATE TABLE products (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    category_id TEXT,
    brand      TEXT,
    model      TEXT,
    key_specs  TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX products_name_idx ON products (name);

CREATE TABLE product_listings (
    product_id TEXT NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    listing_id TEXT NOT NULL REFERENCES listings (id) ON DELETE CASCADE,
    confidence REAL NOT NULL DEFAULT 0,
    matched_by TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (product_id, listing_id)
);

CREATE TABLE price_points (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    product_id  TEXT NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    listing_id  TEXT REFERENCES listings (id) ON DELETE SET NULL,
    price_cents INTEGER NOT NULL,
    observed_at TEXT NOT NULL
);

CREATE INDEX price_points_product_idx ON price_points (product_id, observed_at);

CREATE TABLE searches (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    query           TEXT NOT NULL,
    category_id     TEXT,
    min_price_cents INTEGER,
    max_price_cents INTEGER,
    postal_code     TEXT,
    radius_km       INTEGER,
    interval_seconds INTEGER NOT NULL DEFAULT 900,
    enabled         INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL
);

CREATE TABLE crawl_runs (
    id          TEXT PRIMARY KEY,
    search_id   TEXT REFERENCES searches (id) ON DELETE SET NULL,
    started_at  TEXT NOT NULL,
    finished_at TEXT,
    fetched     INTEGER NOT NULL DEFAULT 0,
    inserted    INTEGER NOT NULL DEFAULT 0,
    updated     INTEGER NOT NULL DEFAULT 0,
    error       TEXT
);

CREATE TABLE notifications (
    id         TEXT PRIMARY KEY,
    kind       TEXT NOT NULL,
    product_id TEXT,
    listing_id TEXT,
    title      TEXT NOT NULL,
    body       TEXT NOT NULL,
    created_at TEXT NOT NULL,
    sent_at    TEXT
);

CREATE TABLE listing_analyses (
    listing_id     TEXT PRIMARY KEY REFERENCES listings (id) ON DELETE CASCADE,
    summary        TEXT,
    deal_score     REAL,
    fair_low_cents INTEGER,
    fair_high_cents INTEGER,
    red_flags      TEXT,
    model          TEXT,
    analyzed_at    TEXT NOT NULL
);

CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
