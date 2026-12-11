PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS app_metadata (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

INSERT OR IGNORE INTO app_metadata (key, value)
VALUES ('schema_version', '1');

INSERT OR IGNORE INTO app_metadata (key, value)
VALUES ('product_id', 'nexora-universal-builder');
