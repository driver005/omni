ALTER TABLE notifications ADD COLUMN read_at TEXT;
CREATE INDEX notifications_created_idx ON notifications (created_at);
