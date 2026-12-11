PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS project_documents (
    id TEXT PRIMARY KEY NOT NULL DEFAULT (lower(hex(randomblob(16)))),
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    document_type TEXT NOT NULL CHECK (document_type IN ('page', 'form', 'data_model', 'workflow')),
    name TEXT NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 120),
    content_json TEXT NOT NULL CHECK (json_valid(content_json)),
    revision INTEGER NOT NULL DEFAULT 1 CHECK (revision >= 1),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE(project_id, document_type, name)
);

CREATE INDEX IF NOT EXISTS idx_project_documents_project_type
    ON project_documents(project_id, document_type, updated_at DESC);

INSERT INTO app_metadata (key, value)
VALUES ('schema_version', '3')
ON CONFLICT(key) DO UPDATE SET value = excluded.value,
    updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now');
