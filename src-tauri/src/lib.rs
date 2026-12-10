use std::fs;
use std::sync::Mutex;

use rusqlite::Connection;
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

            app.manage(DatabaseState {
                connection: Mutex::new(connection),
                database_path: database_path.display().to_string(),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_runtime_status])
        .run(tauri::generate_context!())
        .expect("NEXORA desktop runtime failed");
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    #[test]
    fn initial_schema_creates_metadata_table() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(include_str!("../migrations/0001_initial.sql"))
            .expect("initial migration");
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM app_metadata", [], |row| row.get(0))
            .expect("metadata table query");
        assert_eq!(count, 1);
    }
}
