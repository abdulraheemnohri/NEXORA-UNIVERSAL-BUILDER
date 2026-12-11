PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    migration_hash TEXT NOT NULL CHECK (length(migration_hash) = 64),
    source_revision INTEGER NOT NULL CHECK (source_revision >= 1),
    sql_text TEXT NOT NULL,
    model_json TEXT NOT NULL CHECK (json_valid(model_json)),
    applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE(project_id, migration_hash)
);

CREATE INDEX IF NOT EXISTS idx_schema_migrations_project_applied
    ON schema_migrations(project_id, applied_at DESC);

INSERT INTO app_metadata (key, value)
VALUES ('schema_version', '4')
ON CONFLICT(key) DO UPDATE SET value = excluded.value,
    updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now');
