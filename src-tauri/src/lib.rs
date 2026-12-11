use std::fs;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use tauri::{Manager, State};

struct DatabaseState {
    connection: Mutex<Connection>,
    database_path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeStatus {
    app_version: String,
    platform: String,
    database: String,
    offline_mode: bool,
    database_path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Project {
    id: String,
    name: String,
    description: String,
    status: String,
    created_at: String,
    updated_at: String,
}

#[tauri::command]
fn get_runtime_status(state: State<'_, DatabaseState>) -> Result<RuntimeStatus, String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;

    connection
        .query_row("SELECT COUNT(*) FROM app_metadata", [], |row| {
            row.get::<_, i64>(0)
        })
        .map_err(|error| format!("Local database health check failed: {error}"))?;

    Ok(RuntimeStatus {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
        database: "connected".to_string(),
        offline_mode: true,
        database_path: state.database_path.clone(),
    })
}

#[tauri::command]
fn list_projects(
    state: State<'_, DatabaseState>,
    include_archived: bool,
) -> Result<Vec<Project>, String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    let mut statement = connection
        .prepare(
            "SELECT id, name, description, status, created_at, updated_at
             FROM projects
             WHERE (?1 = 1 OR status = 'active')
             ORDER BY updated_at DESC",
        )
        .map_err(|error| format!("Could not prepare project query: {error}"))?;

    let rows = statement
        .query_map([include_archived], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                status: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })
        .map_err(|error| format!("Could not list projects: {error}"))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not read project row: {error}"))
}

#[tauri::command]
fn create_project(
    state: State<'_, DatabaseState>,
    name: String,
    description: String,
) -> Result<Project, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err("Project name must contain between 1 and 80 characters".to_string());
    }
    let description = description.trim();
    if description.chars().count() > 500 {
        return Err("Project description cannot exceed 500 characters".to_string());
    }

    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    connection
        .execute(
            "INSERT INTO projects (name, description) VALUES (?1, ?2)",
            params![name, description],
        )
        .map_err(|error| format!("Could not create project: {error}"))?;
    let id = connection.last_insert_rowid();
    let _ = id;
    connection
        .query_row(
            "SELECT id, name, description, status, created_at, updated_at
             FROM projects ORDER BY rowid DESC LIMIT 1",
            [],
            |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    status: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            },
        )
        .map_err(|error| format!("Project was created but could not be loaded: {error}"))
}

#[tauri::command]
fn archive_project(state: State<'_, DatabaseState>, project_id: String) -> Result<(), String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    let changed = connection
        .execute(
            "UPDATE projects SET status = 'archived', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?1 AND status = 'active'",
            [project_id],
        )
        .map_err(|error| format!("Could not archive project: {error}"))?;
    if changed == 0 {
        return Err("Project was not found or is already archived".to_string());
    }
    Ok(())
}

#[tauri::command]
fn duplicate_project(
    state: State<'_, DatabaseState>,
    project_id: String,
) -> Result<Project, String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    connection
        .execute(
            "INSERT INTO projects (name, description)
             SELECT substr(name || ' (copy)', 1, 80), description FROM projects
             WHERE id = ?1 AND status = 'active'",
            [project_id],
        )
        .map_err(|error| format!("Could not duplicate project: {error}"))?;
    if connection.changes() == 0 {
        return Err("Active project was not found".to_string());
    }
    connection
        .query_row(
            "SELECT id, name, description, status, created_at, updated_at
             FROM projects ORDER BY rowid DESC LIMIT 1",
            [],
            |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    status: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            },
        )
        .map_err(|error| format!("Project was duplicated but could not be loaded: {error}"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectDocument {
    id: String,
    project_id: String,
    document_type: String,
    name: String,
    content_json: String,
    revision: i64,
    created_at: String,
    updated_at: String,
}

fn read_project_document(connection: &Connection, id: &str) -> Result<ProjectDocument, String> {
    connection
        .query_row(
            "SELECT id, project_id, document_type, name, content_json, revision, created_at, updated_at
             FROM project_documents WHERE id = ?1",
            [id],
            |row| {
                Ok(ProjectDocument {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    document_type: row.get(2)?,
                    name: row.get(3)?,
                    content_json: row.get(4)?,
                    revision: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            },
        )
        .map_err(|error| format!("Could not load project document: {error}"))
}

#[tauri::command]
fn list_project_documents(
    state: State<'_, DatabaseState>,
    project_id: String,
    document_type: Option<String>,
) -> Result<Vec<ProjectDocument>, String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    let exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM projects WHERE id = ?1)",
            [&project_id],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not validate project: {error}"))?;
    if !exists {
        return Err("Project was not found".to_string());
    }
    let mut statement = connection
        .prepare(
            "SELECT id, project_id, document_type, name, content_json, revision, created_at, updated_at
             FROM project_documents WHERE project_id = ?1 AND (?2 IS NULL OR document_type = ?2)
             ORDER BY updated_at DESC",
        )
        .map_err(|error| format!("Could not prepare document query: {error}"))?;
    let rows = statement
        .query_map(params![project_id, document_type], |row| {
            Ok(ProjectDocument {
                id: row.get(0)?,
                project_id: row.get(1)?,
                document_type: row.get(2)?,
                name: row.get(3)?,
                content_json: row.get(4)?,
                revision: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })
        .map_err(|error| format!("Could not list project documents: {error}"))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not read document row: {error}"))
}

#[tauri::command]
fn save_project_document(
    state: State<'_, DatabaseState>,
    project_id: String,
    document_type: String,
    name: String,
    content_json: String,
    expected_revision: Option<i64>,
) -> Result<ProjectDocument, String> {
    if !["page", "form", "data_model", "workflow"].contains(&document_type.as_str()) {
        return Err("Unsupported document type".to_string());
    }
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return Err("Document name must contain between 1 and 120 characters".to_string());
    }
    if content_json.len() > 1_000_000 {
        return Err("Document content cannot exceed 1 MB".to_string());
    }
    serde_json::from_str::<serde_json::Value>(&content_json)
        .map_err(|_| "Document content must be valid JSON".to_string())?;
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    let project_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM projects WHERE id = ?1 AND status = 'active')",
            [&project_id],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not validate project: {error}"))?;
    if !project_exists {
        return Err("Active project was not found".to_string());
    }

    let existing: Option<(String, i64)> = connection
        .query_row(
            "SELECT id, revision FROM project_documents WHERE project_id = ?1 AND document_type = ?2 AND name = ?3",
            params![project_id, document_type, name],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|error| format!("Could not check existing document: {error}"))?;

    let id = if let Some((id, revision)) = existing {
        let expected = expected_revision.ok_or_else(|| {
            "Document already exists; expected_revision is required to update it".to_string()
        })?;
        if expected != revision {
            return Err(format!(
                "Revision conflict: expected {expected}, current revision is {revision}"
            ));
        }
        let changed = connection
            .execute(
                "UPDATE project_documents SET content_json = ?1, revision = revision + 1,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 WHERE id = ?2 AND revision = ?3",
                params![content_json, id, expected],
            )
            .map_err(|error| format!("Could not update project document: {error}"))?;
        if changed == 0 {
            return Err("Revision conflict: document changed during save".to_string());
        }
        id
    } else {
        if expected_revision.is_some() && expected_revision != Some(0) {
            return Err("New documents must use expected_revision 0 or omit it".to_string());
        }
        connection
            .execute(
                "INSERT INTO project_documents (project_id, document_type, name, content_json)
                 VALUES (?1, ?2, ?3, ?4)",
                params![project_id, document_type, name, content_json],
            )
            .map_err(|error| format!("Could not create project document: {error}"))?;
        connection
            .query_row(
                "SELECT id FROM project_documents WHERE rowid = last_insert_rowid()",
                [],
                |row| row.get(0),
            )
            .map_err(|error| format!("Document was created but could not be loaded: {error}"))?
    };
    read_project_document(&connection, &id)
}

#[tauri::command]
fn delete_project_document(
    state: State<'_, DatabaseState>,
    project_id: String,
    document_id: String,
    expected_revision: i64,
) -> Result<(), String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    let changed = connection
        .execute(
            "DELETE FROM project_documents WHERE id = ?1 AND project_id = ?2 AND revision = ?3",
            params![document_id, project_id, expected_revision],
        )
        .map_err(|error| format!("Could not delete project document: {error}"))?;
    if changed == 0 {
        return Err(
            "Document was not found in this project or its revision has changed".to_string(),
        );
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            fs::create_dir_all(&app_data_dir)?;

            let database_path = app_data_dir.join("nexora.sqlite3");
            let connection = Connection::open(&database_path)?;
            connection.pragma_update(None, "foreign_keys", "ON")?;
            connection.execute_batch(include_str!("../migrations/0001_initial.sql"))?;
            connection.execute_batch(include_str!("../migrations/0002_projects.sql"))?;
            connection.execute_batch(include_str!("../migrations/0003_project_documents.sql"))?;

            app.manage(DatabaseState {
                connection: Mutex::new(connection),
                database_path: database_path.display().to_string(),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_runtime_status,
            list_projects,
            create_project,
            archive_project,
            duplicate_project,
            list_project_documents,
            save_project_document,
            delete_project_document
        ])
        .run(tauri::generate_context!())
        .expect("NEXORA desktop runtime failed");
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    fn migrated_database() -> Connection {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(include_str!("../migrations/0001_initial.sql"))
            .expect("initial migration");
        connection
            .execute_batch(include_str!("../migrations/0002_projects.sql"))
            .expect("projects migration");
        connection
            .execute_batch(include_str!("../migrations/0003_project_documents.sql"))
            .expect("project documents migration");
        connection
    }

    #[test]
    fn migrations_create_metadata_and_projects_tables() {
        let connection = migrated_database();
        let version: String = connection
            .query_row(
                "SELECT value FROM app_metadata WHERE key = 'schema_version'",
                [],
                |row| row.get(0),
            )
            .expect("schema version");
        assert_eq!(version, "3");
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
            .expect("projects table query");
        assert_eq!(count, 0);
        let documents: i64 = connection
            .query_row("SELECT COUNT(*) FROM project_documents", [], |row| {
                row.get(0)
            })
            .expect("documents table query");
        assert_eq!(documents, 0);
    }

    #[test]
    fn project_insert_and_archive_are_persistent() {
        let connection = migrated_database();
        connection
            .execute(
                "INSERT INTO projects (name, description) VALUES (?1, ?2)",
                params!["Water Complaints", "Local service desk"],
            )
            .expect("insert project");
        connection
            .execute(
                "UPDATE projects SET status = 'archived' WHERE name = ?1",
                ["Water Complaints"],
            )
            .expect("archive project");
        let status: String = connection
            .query_row(
                "SELECT status FROM projects WHERE name = ?1",
                ["Water Complaints"],
                |row| row.get(0),
            )
            .expect("project status");
        assert_eq!(status, "archived");
    }

    #[test]
    fn project_documents_are_scoped_and_revisioned() {
        let connection = migrated_database();
        connection
            .execute(
                "INSERT INTO projects (id, name) VALUES ('p1', 'Project One')",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO projects (id, name) VALUES ('p2', 'Project Two')",
                [],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO project_documents (project_id, document_type, name, content_json) VALUES (?1, ?2, ?3, ?4)",
                params!["p1", "form", "Complaint Form", r#"{"fields":[]}"#],
            )
            .unwrap();
        let id: String = connection
            .query_row(
                "SELECT id FROM project_documents WHERE project_id='p1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let changed = connection
            .execute(
                "UPDATE project_documents SET content_json='{}', revision=revision+1 WHERE id=?1 AND project_id='p2' AND revision=1",
                [&id],
            )
            .unwrap();
        assert_eq!(changed, 0);
        let revision: i64 = connection
            .query_row(
                "SELECT revision FROM project_documents WHERE id=?1",
                [&id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(revision, 1);
    }

    #[test]
    fn project_documents_reject_invalid_json_and_types() {
        let connection = migrated_database();
        connection
            .execute(
                "INSERT INTO projects (id, name) VALUES ('p1', 'Project One')",
                [],
            )
            .unwrap();
        let invalid = connection.execute(
            "INSERT INTO project_documents (project_id, document_type, name, content_json) VALUES ('p1', 'form', 'Bad', 'not-json')",
            [],
        );
        assert!(invalid.is_err());
        let invalid_type = connection.execute(
            "INSERT INTO project_documents (project_id, document_type, name, content_json) VALUES ('p1', 'script', 'Bad', '{}')",
            [],
        );
        assert!(invalid_type.is_err());
    }

    use rusqlite::params;
}
