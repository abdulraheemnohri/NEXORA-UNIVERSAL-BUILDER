use std::fs;
use std::sync::Mutex;

use rusqlite::{
    params, params_from_iter,
    types::{Value as SqlValue, ValueRef},
    Connection, OptionalExtension,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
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
struct SchemaMigration {
    migration_hash: String,
    source_revision: i64,
    sql_text: String,
    applied_at: String,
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

fn valid_sql_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_alphabetic())
        && chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
        && value.len() <= 64
}

fn sql_quote(value: &str) -> String {
    format!("\"{value}\"")
}

fn compile_data_model_sql(content_json: &str) -> Result<String, String> {
    let model: serde_json::Value = serde_json::from_str(content_json)
        .map_err(|error| format!("Data model JSON is invalid: {error}"))?;
    let entities = model
        .get("entities")
        .and_then(|value| value.as_array())
        .ok_or_else(|| "Data model must contain an entities array".to_string())?;
    if entities.is_empty() {
        return Err("Data model must contain at least one entity".to_string());
    }

    let mut entity_ids = std::collections::HashMap::new();
    let mut entity_names = std::collections::HashSet::new();
    let mut statements = Vec::new();
    let allowed_types = [
        "text", "integer", "decimal", "boolean", "date", "datetime", "json",
    ];

    for entity in entities {
        let id = entity
            .get("id")
            .and_then(|value| value.as_str())
            .ok_or_else(|| "Every entity must have a string id".to_string())?;
        let name = entity
            .get("name")
            .and_then(|value| value.as_str())
            .ok_or_else(|| "Every entity must have a name".to_string())?;
        if !valid_sql_identifier(name) {
            return Err(format!("Invalid entity identifier: {name}"));
        }
        if entity_ids
            .insert(id.to_string(), name.to_string())
            .is_some()
        {
            return Err(format!("Duplicate entity id: {id}"));
        }
        if !entity_names.insert(name.to_ascii_lowercase()) {
            return Err(format!("Duplicate entity name: {name}"));
        }
        let fields = entity
            .get("fields")
            .and_then(|value| value.as_array())
            .ok_or_else(|| format!("Entity {name} must contain a fields array"))?;
        let mut field_names = std::collections::HashSet::new();
        let mut columns = vec!["\"id\" TEXT PRIMARY KEY NOT NULL".to_string()];
        for field in fields {
            let field_name = field
                .get("name")
                .and_then(|value| value.as_str())
                .ok_or_else(|| format!("Entity {name} contains a field without a name"))?;
            if !valid_sql_identifier(field_name) {
                return Err(format!("Invalid field identifier in {name}: {field_name}"));
            }
            let normalized = field_name.to_ascii_lowercase();
            if !field_names.insert(normalized.clone()) {
                return Err(format!("Duplicate field name in {name}: {field_name}"));
            }
            if normalized == "id" {
                return Err(format!(
                    "Field name 'id' is reserved in entity {name}; the runtime adds its own primary key"
                ));
            }
            let field_type = field
                .get("fieldType")
                .and_then(|value| value.as_str())
                .ok_or_else(|| format!("Field {name}.{field_name} has no data type"))?;
            if !allowed_types.contains(&field_type) {
                return Err(format!(
                    "Unsupported data type for {name}.{field_name}: {field_type}"
                ));
            }
            let sql_type = match field_type {
                "integer" | "boolean" => "INTEGER",
                "decimal" => "REAL",
                _ => "TEXT",
            };
            let required = field
                .get("required")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let unique = field
                .get("unique")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let mut column = format!("{} {}", sql_quote(field_name), sql_type);
            if required {
                column.push_str(" NOT NULL");
            }
            if unique {
                column.push_str(" UNIQUE");
            }
            columns.push(column);
        }
        statements.push(format!(
            "CREATE TABLE {} (\n  {}\n);",
            sql_quote(name),
            columns.join(",\n  ")
        ));
    }

    let relationships = model
        .get("relationships")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let mut relation_keys = std::collections::HashSet::new();
    for relation in relationships {
        let from_id = relation
            .get("fromEntityId")
            .and_then(|value| value.as_str())
            .ok_or_else(|| "Relationship is missing fromEntityId".to_string())?;
        let to_id = relation
            .get("toEntityId")
            .and_then(|value| value.as_str())
            .ok_or_else(|| "Relationship is missing toEntityId".to_string())?;
        let cardinality = relation
            .get("cardinality")
            .and_then(|value| value.as_str())
            .ok_or_else(|| "Relationship is missing cardinality".to_string())?;
        let from_name = entity_ids
            .get(from_id)
            .ok_or_else(|| format!("Relationship references unknown source entity: {from_id}"))?;
        let to_name = entity_ids
            .get(to_id)
            .ok_or_else(|| format!("Relationship references unknown target entity: {to_id}"))?;
        if !["one-to-one", "one-to-many", "many-to-many"].contains(&cardinality) {
            return Err(format!(
                "Unsupported relationship cardinality: {cardinality}"
            ));
        }
        let key = format!("{}:{}", from_id, to_id);
        if !relation_keys.insert(key) {
            return Err("Duplicate relationship definition".to_string());
        }
        match cardinality {
            "one-to-one" | "one-to-many" => {
                let fk = format!("{}_id", from_name.to_ascii_lowercase());
                let target_entity = entities
                    .iter()
                    .find(|entity| entity.get("id").and_then(|value| value.as_str()) == Some(to_id))
                    .expect("validated target entity");
                let target_fields = target_entity
                    .get("fields")
                    .and_then(|value| value.as_array())
                    .expect("validated fields array");
                if target_fields.iter().any(|field| {
                    field
                        .get("name")
                        .and_then(|value| value.as_str())
                        .is_some_and(|name| name.eq_ignore_ascii_case(&fk))
                }) {
                    return Err(format!(
                        "Relationship column {fk} conflicts with an existing field in {to_name}"
                    ));
                }
                statements.push(format!(
                    "ALTER TABLE {} ADD COLUMN {} TEXT{} REFERENCES {}(\"id\");",
                    sql_quote(to_name),
                    sql_quote(&fk),
                    if cardinality == "one-to-one" {
                        " UNIQUE"
                    } else {
                        ""
                    },
                    sql_quote(from_name)
                ));
            }
            "many-to-many" => {
                let join_name = format!(
                    "rel_{}_{}",
                    from_name.to_ascii_lowercase(),
                    to_name.to_ascii_lowercase()
                );
                if entity_names.contains(&join_name.to_ascii_lowercase()) {
                    return Err(format!(
                        "Generated relationship table name conflicts with entity: {join_name}"
                    ));
                }
                statements.push(format!(
                    "CREATE TABLE {} (\n  {} TEXT NOT NULL REFERENCES {}(\"id\"),\n  {} TEXT NOT NULL REFERENCES {}(\"id\"),\n  PRIMARY KEY ({}, {})\n);",
                    sql_quote(&join_name),
                    sql_quote(&format!("{}_id", from_name.to_ascii_lowercase())),
                    sql_quote(from_name),
                    sql_quote(&format!("{}_id", to_name.to_ascii_lowercase())),
                    sql_quote(to_name),
                    sql_quote(&format!("{}_id", from_name.to_ascii_lowercase())),
                    sql_quote(&format!("{}_id", to_name.to_ascii_lowercase()))
                ));
            }
            _ => unreachable!(),
        }
    }
    Ok(statements.join("\n\n"))
}

fn apply_data_model_migration_to_connection(
    connection: &mut Connection,
    project_id: &str,
    content_json: &str,
    source_revision: i64,
) -> Result<String, String> {
    if content_json.len() > 1_000_000 {
        return Err("Data model migration cannot exceed 1 MB".to_string());
    }
    if source_revision < 1 {
        return Err("Save the data model before applying a migration".to_string());
    }
    let sql_text = compile_data_model_sql(content_json)?;
    let migration_hash = format!("{:x}", Sha256::digest(content_json.as_bytes()));
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Could not start schema migration transaction: {error}"))?;
    let project_exists: bool = transaction
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM projects WHERE id = ?1 AND status = 'active')",
            [project_id],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not validate migration project: {error}"))?;
    if !project_exists {
        return Err("Active project was not found".to_string());
    }
    let already_applied: bool = transaction
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE project_id = ?1 AND migration_hash = ?2)",
            params![project_id, migration_hash],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not check migration history: {error}"))?;
    if already_applied {
        return Ok(migration_hash);
    }
    transaction
        .execute_batch(&sql_text)
        .map_err(|error| format!("Schema migration was rolled back: {error}"))?;
    transaction
        .execute(
            "INSERT INTO schema_migrations (project_id, migration_hash, source_revision, sql_text, model_json)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![project_id, migration_hash, source_revision, sql_text, content_json],
        )
        .map_err(|error| format!("Could not record schema migration: {error}"))?;
    transaction
        .commit()
        .map_err(|error| format!("Could not commit schema migration: {error}"))?;
    Ok(migration_hash)
}

#[tauri::command]
fn apply_data_model_migration(
    state: State<'_, DatabaseState>,
    project_id: String,
    content_json: String,
    source_revision: i64,
) -> Result<String, String> {
    let mut connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    apply_data_model_migration_to_connection(
        &mut connection,
        &project_id,
        &content_json,
        source_revision,
    )
}

#[tauri::command]
fn list_schema_migrations(
    state: State<'_, DatabaseState>,
    project_id: String,
) -> Result<Vec<SchemaMigration>, String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    let mut statement = connection
        .prepare(
            "SELECT migration_hash, source_revision, sql_text, applied_at
             FROM schema_migrations
             WHERE project_id = ?1
             ORDER BY id DESC",
        )
        .map_err(|error| format!("Could not prepare migration history query: {error}"))?;
    let rows = statement
        .query_map([project_id], |row| {
            Ok(SchemaMigration {
                migration_hash: row.get(0)?,
                source_revision: row.get(1)?,
                sql_text: row.get(2)?,
                applied_at: row.get(3)?,
            })
        })
        .map_err(|error| format!("Could not list schema migrations: {error}"))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not read migration history row: {error}"))
}



fn applied_model_entity(
    connection: &Connection,
    project_id: &str,
    entity_id: &str,
) -> Result<(String, Vec<serde_json::Value>), String> {
    let model_json: String = connection
        .query_row(
            "SELECT model_json FROM schema_migrations WHERE project_id = ?1 ORDER BY id DESC LIMIT 1",
            [project_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| format!("Could not load applied data model: {error}"))?
        .ok_or_else(|| "Apply a data model migration before using runtime records".to_string())?;
    compile_data_model_sql(&model_json)?;
    let model: serde_json::Value = serde_json::from_str(&model_json)
        .map_err(|error| format!("Applied data model is invalid: {error}"))?;
    let entity = model
        .get("entities")
        .and_then(serde_json::Value::as_array)
        .and_then(|entities| {
            entities.iter().find(|entity| {
                entity.get("id").and_then(serde_json::Value::as_str) == Some(entity_id)
            })
        })
        .ok_or_else(|| "Entity is not part of the latest applied data model".to_string())?;
    let table = entity
        .get("name")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "Applied entity has no valid table name".to_string())?
        .to_string();
    let fields = entity
        .get("fields")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .ok_or_else(|| "Applied entity has no field definitions".to_string())?;
    Ok((table, fields))
}

fn record_values(
    fields: &[serde_json::Value],
    values: &serde_json::Value,
) -> Result<Vec<(String, SqlValue)>, String> {
    let object = values
        .as_object()
        .ok_or_else(|| "Record values must be a JSON object".to_string())?;
    if object.len() > fields.len() {
        return Err("Record contains fields not defined in the applied data model".to_string());
    }
    let mut result = Vec::new();
    for (name, value) in object {
        let field = fields
            .iter()
            .find(|field| {
                field.get("name").and_then(serde_json::Value::as_str) == Some(name.as_str())
            })
            .ok_or_else(|| format!("Unknown field: {name}"))?;
        let field_type = field
            .get("fieldType")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("Field {name} has no data type"))?;
        let sql_value = if value.is_null() {
            SqlValue::Null
        } else {
            match field_type {
                "text" | "date" | "datetime" => SqlValue::Text(
                    value
                        .as_str()
                        .ok_or_else(|| format!("Field {name} must be a string"))?
                        .to_string(),
                ),
                "integer" => SqlValue::Integer(
                    value
                        .as_i64()
                        .ok_or_else(|| format!("Field {name} must be an integer"))?,
                ),
                "decimal" => SqlValue::Real(
                    value
                        .as_f64()
                        .ok_or_else(|| format!("Field {name} must be a number"))?,
                ),
                "boolean" => SqlValue::Integer(
                    if value
                        .as_bool()
                        .ok_or_else(|| format!("Field {name} must be true or false"))?
                    {
                        1
                    } else {
                        0
                    },
                ),
                "json" => SqlValue::Text(
                    serde_json::to_string(value)
                        .map_err(|error| format!("Could not encode field {name}: {error}"))?,
                ),
                _ => return Err(format!("Unsupported field type for {name}")),
            }
        };
        result.push((name.clone(), sql_value));
    }
    Ok(result)
}

fn create_runtime_record(
    connection: &Connection,
    project_id: &str,
    entity_id: &str,
    values: &serde_json::Value,
) -> Result<String, String> {
    let project_active: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM projects WHERE id = ?1 AND status = 'active')",
            [project_id],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not validate project: {error}"))?;
    if !project_active {
        return Err("Active project was not found".to_string());
    }
    let (table, fields) = applied_model_entity(connection, project_id, entity_id)?;
    let values = record_values(&fields, values)?;
    let mut columns = vec!["\"id\"".to_string()];
    let mut placeholders = vec!["lower(hex(randomblob(16)))".to_string()];
    let mut parameters = Vec::new();
    for (name, value) in values {
        columns.push(sql_quote(&name));
        placeholders.push("?".to_string());
        parameters.push(value);
    }
    let sql = format!(
        "INSERT INTO {} ({}) VALUES ({})",
        sql_quote(&table),
        columns.join(", "),
        placeholders.join(", ")
    );
    connection
        .execute(&sql, params_from_iter(parameters.iter()))
        .map_err(|error| format!("Could not create record: {error}"))?;
    connection
        .query_row(
            &format!("SELECT id FROM {} WHERE rowid = last_insert_rowid()", sql_quote(&table)),
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Record was created but could not be loaded: {error}"))
}

fn list_runtime_records(
    connection: &Connection,
    project_id: &str,
    entity_id: &str,
    limit: i64,
    offset: i64,
) -> Result<Vec<serde_json::Value>, String> {
    let (table, _) = applied_model_entity(connection, project_id, entity_id)?;
    let limit = limit.clamp(1, 500);
    let offset = offset.max(0);
    let sql = format!(
        "SELECT * FROM {} ORDER BY rowid DESC LIMIT ?1 OFFSET ?2",
        sql_quote(&table)
    );
    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| format!("Could not prepare record query: {error}"))?;
    let column_names = statement
        .column_names()
        .iter()
        .map(|name| name.to_string())
        .collect::<Vec<_>>();
    let rows = statement
        .query_map(params![limit, offset], |row| {
            let mut object = serde_json::Map::new();
            for (index, name) in column_names.iter().enumerate() {
                let value = match row.get_ref(index)? {
                    ValueRef::Null => serde_json::Value::Null,
                    ValueRef::Integer(value) => serde_json::Value::from(value),
                    ValueRef::Real(value) => serde_json::Value::from(value),
                    ValueRef::Text(value) => {
                        serde_json::Value::String(String::from_utf8_lossy(value).into_owned())
                    }
                    ValueRef::Blob(value) => {
                        serde_json::Value::String(format!("[{} bytes]", value.len()))
                    }
                };
                object.insert(name.clone(), value);
            }
            Ok(serde_json::Value::Object(object))
        })
        .map_err(|error| format!("Could not query records: {error}"))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not read record: {error}"))
}

fn update_runtime_record(
    connection: &Connection,
    project_id: &str,
    entity_id: &str,
    record_id: &str,
    values: &serde_json::Value,
) -> Result<(), String> {
    let (table, fields) = applied_model_entity(connection, project_id, entity_id)?;
    let values = record_values(&fields, values)?;
    if values.is_empty() {
        return Err("Provide at least one field to update".to_string());
    }
    let assignments = values
        .iter()
        .map(|(name, _)| format!("{} = ?", sql_quote(name)))
        .collect::<Vec<_>>();
    let mut parameters = values
        .into_iter()
        .map(|(_, value)| value)
        .collect::<Vec<_>>();
    parameters.push(SqlValue::Text(record_id.to_string()));
    let sql = format!(
        "UPDATE {} SET {} WHERE \"id\" = ?",
        sql_quote(&table),
        assignments.join(", ")
    );
    let changed = connection
        .execute(&sql, params_from_iter(parameters.iter()))
        .map_err(|error| format!("Could not update record: {error}"))?;
    if changed == 0 {
        return Err("Record was not found".to_string());
    }
    Ok(())
}

fn delete_runtime_record(
    connection: &Connection,
    project_id: &str,
    entity_id: &str,
    record_id: &str,
) -> Result<(), String> {
    let (table, _) = applied_model_entity(connection, project_id, entity_id)?;
    let changed = connection
        .execute(
            &format!("DELETE FROM {} WHERE \"id\" = ?1", sql_quote(&table)),
            [record_id],
        )
        .map_err(|error| format!("Could not delete record: {error}"))?;
    if changed == 0 {
        return Err("Record was not found".to_string());
    }
    Ok(())
}

#[tauri::command]
fn create_runtime_record_command(
    state: State<'_, DatabaseState>,
    project_id: String,
    entity_id: String,
    values: serde_json::Value,
) -> Result<String, String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    create_runtime_record(&connection, &project_id, &entity_id, &values)
}

#[tauri::command]
fn list_runtime_records_command(
    state: State<'_, DatabaseState>,
    project_id: String,
    entity_id: String,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<serde_json::Value>, String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    list_runtime_records(
        &connection,
        &project_id,
        &entity_id,
        limit.unwrap_or(100),
        offset.unwrap_or(0),
    )
}

#[tauri::command]
fn update_runtime_record_command(
    state: State<'_, DatabaseState>,
    project_id: String,
    entity_id: String,
    record_id: String,
    values: serde_json::Value,
) -> Result<(), String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    update_runtime_record(&connection, &project_id, &entity_id, &record_id, &values)
}

#[tauri::command]
fn delete_runtime_record_command(
    state: State<'_, DatabaseState>,
    project_id: String,
    entity_id: String,
    record_id: String,
) -> Result<(), String> {
    let connection = state
        .connection
        .lock()
        .map_err(|_| "Local database lock is unavailable".to_string())?;
    delete_runtime_record(&connection, &project_id, &entity_id, &record_id)
}

#[tauri::command]
fn preview_data_model_migration(content_json: String) -> Result<String, String> {
    if content_json.len() > 1_000_000 {
        return Err("Data model preview cannot exceed 1 MB".to_string());
    }
    compile_data_model_sql(&content_json)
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
            connection.execute_batch(include_str!("../migrations/0004_schema_migrations.sql"))?;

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
            delete_project_document,
            preview_data_model_migration,
            apply_data_model_migration,
            list_schema_migrations,
            create_runtime_record_command,
            list_runtime_records_command,
            update_runtime_record_command,
            delete_runtime_record_command
        ])
        .run(tauri::generate_context!())
        .expect("NEXORA desktop runtime failed");
}

#[cfg(test)]
mod tests {
    use super::{apply_data_model_migration_to_connection, compile_data_model_sql};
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
            .execute_batch(include_str!("../migrations/0004_schema_migrations.sql"))
            .expect("schema migrations ledger");
        connection
    }

    #[test]
    fn data_model_compiler_generates_safe_tables_and_relationships() {
        let model = serde_json::json!({
            "entities": [
                {"id":"customer","name":"Customer","fields":[{"name":"full_name","fieldType":"text","required":true,"unique":false}]},
                {"id":"complaint","name":"Complaint","fields":[{"name":"summary","fieldType":"text","required":true,"unique":false}]},
                {"id":"tag","name":"Tag","fields":[]}
            ],
            "relationships": [
                {"fromEntityId":"customer","toEntityId":"complaint","cardinality":"one-to-many"},
                {"fromEntityId":"complaint","toEntityId":"tag","cardinality":"many-to-many"}
            ]
        });
        let sql = compile_data_model_sql(&model.to_string()).expect("valid model SQL");
        assert!(sql.contains("CREATE TABLE \"Customer\""));
        assert!(sql.contains("\"full_name\" TEXT NOT NULL"));
        assert!(sql.contains(
            "ALTER TABLE \"Complaint\" ADD COLUMN \"customer_id\" TEXT REFERENCES \"Customer\""
        ));
        assert!(sql.contains("CREATE TABLE \"rel_complaint_tag\""));
        assert!(sql.contains("PRIMARY KEY (\"complaint_id\", \"tag_id\")"));
    }

    #[test]
    fn data_model_compiler_rejects_unsafe_identifiers_and_missing_relationships() {
        let invalid_name = serde_json::json!({
            "entities":[{"id":"one","name":"Customer; DROP TABLE projects","fields":[]}]
        });
        assert!(compile_data_model_sql(&invalid_name.to_string()).is_err());

        let missing_target = serde_json::json!({
            "entities":[{"id":"one","name":"Customer","fields":[]}],
            "relationships":[{"fromEntityId":"one","toEntityId":"missing","cardinality":"one-to-many"}]
        });
        assert!(compile_data_model_sql(&missing_target.to_string()).is_err());
    }

    #[test]
    fn data_model_compiler_rejects_duplicate_fields_and_unknown_types() {
        let duplicate = serde_json::json!({
            "entities":[{"id":"one","name":"Customer","fields":[
                {"name":"email","fieldType":"text"},
                {"name":"Email","fieldType":"text"}
            ]}]
        });
        assert!(compile_data_model_sql(&duplicate.to_string()).is_err());

        let unknown_type = serde_json::json!({
            "entities":[{"id":"one","name":"Customer","fields":[
                {"name":"payload","fieldType":"blob"}
            ]}]
        });
        assert!(compile_data_model_sql(&unknown_type.to_string()).is_err());
    }

    #[test]
    fn data_model_compiler_rejects_duplicate_relationships_and_foreign_key_collisions() {
        let duplicate = serde_json::json!({
            "entities":[
                {"id":"a","name":"Account","fields":[]},
                {"id":"b","name":"Bill","fields":[]}
            ],
            "relationships":[
                {"fromEntityId":"a","toEntityId":"b","cardinality":"one-to-many"},
                {"fromEntityId":"a","toEntityId":"b","cardinality":"one-to-one"}
            ]
        });
        assert!(compile_data_model_sql(&duplicate.to_string()).is_err());

        let collision = serde_json::json!({
            "entities":[
                {"id":"a","name":"Account","fields":[]},
                {"id":"b","name":"Bill","fields":[{"name":"account_id","fieldType":"text"}]}
            ],
            "relationships":[
                {"fromEntityId":"a","toEntityId":"b","cardinality":"one-to-many"}
            ]
        });
        assert!(compile_data_model_sql(&collision.to_string()).is_err());
    }

    #[test]
    fn schema_migration_apply_is_transactional_and_idempotent() {
        let mut connection = migrated_database();
        connection
            .execute(
                "INSERT INTO projects (id, name) VALUES ('p1', 'Project One')",
                [],
            )
            .expect("insert project");
        let model = serde_json::json!({
            "entities": [{
                "id":"customer",
                "name":"Customer",
                "fields":[{"name":"full_name","fieldType":"text","required":true,"unique":false}]
            }],
            "relationships": []
        });
        let content = model.to_string();
        let first = apply_data_model_migration_to_connection(&mut connection, "p1", &content, 2)
            .expect("first migration");
        let second = apply_data_model_migration_to_connection(&mut connection, "p1", &content, 2)
            .expect("idempotent repeat");
        assert_eq!(first, second);
        let history_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM schema_migrations WHERE project_id='p1'",
                [],
                |row| row.get(0),
            )
            .expect("migration history count");
        assert_eq!(history_count, 1);
        let table_exists: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='Customer')",
                [],
                |row| row.get(0),
            )
            .expect("generated table exists");
        assert!(table_exists);
    }

    #[test]
    fn schema_migration_failure_rolls_back_without_history_entry() {
        let mut connection = migrated_database();
        connection
            .execute(
                "INSERT INTO projects (id, name) VALUES ('p1', 'Project One')",
                [],
            )
            .expect("insert project");
        let model = serde_json::json!({
            "entities": [
                {"id":"new","name":"NewEntity","fields":[]},
                {"id":"existing","name":"projects","fields":[]}
            ],
            "relationships": []
        });
        assert!(apply_data_model_migration_to_connection(
            &mut connection,
            "p1",
            &model.to_string(),
            1
        )
        .is_err());
        let created: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='NewEntity')",
                [],
                |row| row.get(0),
            )
            .expect("new table lookup");
        assert!(!created);
        let history_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM schema_migrations WHERE project_id='p1'",
                [],
                |row| row.get(0),
            )
            .expect("history count");
        assert_eq!(history_count, 0);
    }


    #[test]
    fn runtime_crud_uses_applied_model_and_parameterized_values() {
        let mut connection = migrated_database();
        connection
            .execute(
                "INSERT INTO projects (id, name) VALUES ('p1', 'Project One')",
                [],
            )
            .expect("project");
        let model = serde_json::json!({
            "entities": [{
                "id":"customer", "name":"Customer",
                "fields":[
                    {"name":"full_name","fieldType":"text","required":true,"unique":false},
                    {"name":"age","fieldType":"integer","required":false,"unique":false},
                    {"name":"active","fieldType":"boolean","required":false,"unique":false}
                ]
            }],
            "relationships": []
        });
        apply_data_model_migration_to_connection(&mut connection, "p1", &model.to_string(), 1)
            .expect("apply model");
        let values = serde_json::json!({"full_name":"O'Brien; DROP TABLE projects; --","age":32,"active":true});
        let id =
            create_runtime_record(&connection, "p1", "customer", &values).expect("create record");
        let records =
            list_runtime_records(&connection, "p1", "customer", 100, 0).expect("list records");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["full_name"], values["full_name"]);
        assert_eq!(records[0]["age"], 32);
        update_runtime_record(
            &connection,
            "p1",
            "customer",
            &id,
            &serde_json::json!({"age":33}),
        )
        .expect("update record");
        let updated =
            list_runtime_records(&connection, "p1", "customer", 100, 0).expect("list updated");
        assert_eq!(updated[0]["age"], 33);
        delete_runtime_record(&connection, "p1", "customer", &id).expect("delete record");
        assert!(
            list_runtime_records(&connection, "p1", "customer", 100, 0)
                .expect("list empty")
                .is_empty()
        );
        let project_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
            .expect("projects remain");
        assert_eq!(project_count, 1);
    }

    #[test]
    fn runtime_crud_rejects_unknown_entities_fields_and_invalid_types() {
        let mut connection = migrated_database();
        connection
            .execute(
                "INSERT INTO projects (id, name) VALUES ('p1', 'Project One')",
                [],
            )
            .expect("project");
        let model = serde_json::json!({
            "entities": [{"id":"customer","name":"Customer","fields":[
                {"name":"age","fieldType":"integer","required":false,"unique":false}
            ]}],
            "relationships": []
        });
        apply_data_model_migration_to_connection(&mut connection, "p1", &model.to_string(), 1)
            .expect("apply model");
        assert!(create_runtime_record(&connection, "p1", "missing", &serde_json::json!({})).is_err());
        assert!(
            create_runtime_record(
                &connection,
                "p1",
                "customer",
                &serde_json::json!({"unknown":"x"})
            )
            .is_err()
        );
        assert!(
            create_runtime_record(
                &connection,
                "p1",
                "customer",
                &serde_json::json!({"age":"not an integer"})
            )
            .is_err()
        );
        assert!(
            create_runtime_record(
                &connection,
                "missing-project",
                "customer",
                &serde_json::json!({})
            )
            .is_err()
        );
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
        assert_eq!(version, "4");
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
