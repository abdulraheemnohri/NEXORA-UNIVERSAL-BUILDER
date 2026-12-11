use std::fs;
use std::sync::Mutex;

use rusqlite::{params, Connection};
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
            duplicate_project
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
        assert_eq!(version, "2");
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
            .expect("projects table query");
        assert_eq!(count, 0);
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

    use rusqlite::params;
}
