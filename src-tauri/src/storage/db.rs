use std::{
    fmt,
    path::{Path, PathBuf},
};

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::template::{defaults, schema::LabelTemplate, validator};

const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "001_initial",
    sql: include_str!("migrations/001_initial.sql"),
}];

#[derive(Debug, Clone, Copy)]
struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

#[derive(Debug)]
pub enum DbError {
    Sqlite(rusqlite::Error),
    Serde(serde_json::Error),
    Validation(String),
}

impl fmt::Display for DbError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Sqlite(error) => write!(formatter, "{error}"),
            DbError::Serde(error) => write!(formatter, "{error}"),
            DbError::Validation(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(value: rusqlite::Error) -> Self {
        DbError::Sqlite(value)
    }
}

impl From<serde_json::Error> for DbError {
    fn from(value: serde_json::Error) -> Self {
        DbError::Serde(value)
    }
}

#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf,
}

impl Database {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn initialize(&self) -> Result<(), DbError> {
        initialize(&self.path)
    }

    pub fn list_templates(&self) -> Result<Vec<LabelTemplate>, DbError> {
        let connection = open_configured(&self.path)?;
        list_templates(&connection)
    }

    pub fn get_template(&self, template_id: &str) -> Result<Option<LabelTemplate>, DbError> {
        let connection = open_configured(&self.path)?;
        get_template(&connection, template_id)
    }

    pub fn upsert_template(&self, template: &LabelTemplate) -> Result<(), DbError> {
        let connection = open_configured(&self.path)?;
        upsert_template(&connection, template)
    }

    pub fn delete_template(&self, template_id: &str) -> Result<bool, DbError> {
        let connection = open_configured(&self.path)?;
        delete_template(&connection, template_id)
    }
}

pub fn initialize(database_path: &Path) -> Result<(), DbError> {
    let connection = open_configured(database_path)?;
    ensure_default_templates(&connection)?;
    Ok(())
}

fn open_configured(database_path: &Path) -> Result<Connection, DbError> {
    let mut connection = Connection::open(database_path)?;
    configure_connection(&connection)?;
    apply_migrations(&mut connection)?;
    Ok(connection)
}

fn configure_connection(connection: &Connection) -> Result<(), DbError> {
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.pragma_update(None, "busy_timeout", 5000)?;
    Ok(())
}

fn ensure_default_templates(connection: &Connection) -> Result<(), DbError> {
    let template = defaults::asset_50x30_template();
    if get_template(connection, &template.id)?.is_none() {
        upsert_template(connection, &template)?;
    }
    Ok(())
}

fn list_templates(connection: &Connection) -> Result<Vec<LabelTemplate>, DbError> {
    let mut statement = connection
        .prepare("SELECT content_json FROM templates ORDER BY updated_at DESC, created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut templates = Vec::new();

    for row in rows {
        let content = row?;
        templates.push(serde_json::from_str(&content)?);
    }

    Ok(templates)
}

fn get_template(
    connection: &Connection,
    template_id: &str,
) -> Result<Option<LabelTemplate>, DbError> {
    let content = connection
        .query_row(
            "SELECT content_json FROM templates WHERE id = ?1",
            params![template_id],
            |row| row.get::<_, String>(0),
        )
        .optional()?;

    content
        .map(|content| serde_json::from_str(&content).map_err(DbError::from))
        .transpose()
}

fn upsert_template(connection: &Connection, template: &LabelTemplate) -> Result<(), DbError> {
    validator::validate_template(template).map_err(DbError::Validation)?;
    let content = serde_json::to_string(template)?;
    let mode = serde_json::to_value(&template.mode)?
        .as_str()
        .unwrap_or("structured")
        .to_string();

    connection.execute(
        "INSERT INTO templates (id, name, mode, version, content_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
           name = excluded.name,
           mode = excluded.mode,
           version = excluded.version,
           content_json = excluded.content_json,
           updated_at = excluded.updated_at",
        params![
            template.id,
            template.name,
            mode,
            template.version,
            content,
            template.created_at,
            template.updated_at
        ],
    )?;

    Ok(())
}

fn delete_template(connection: &Connection, template_id: &str) -> Result<bool, DbError> {
    let affected =
        connection.execute("DELETE FROM templates WHERE id = ?1", params![template_id])?;
    Ok(affected > 0)
}

fn apply_migrations(connection: &mut Connection) -> Result<(), DbError> {
    ensure_migration_table(connection)?;

    for migration in MIGRATIONS {
        if migration_already_applied(connection, migration.version)? {
            continue;
        }

        let transaction = connection.transaction()?;
        transaction.execute_batch(migration.sql)?;
        transaction.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
            params![migration.version, migration.name, Utc::now().to_rfc3339()],
        )?;
        transaction.commit()?;
    }

    Ok(())
}

fn ensure_migration_table(connection: &Connection) -> Result<(), DbError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;
    Ok(())
}

fn migration_already_applied(connection: &Connection, version: i64) -> Result<bool, DbError> {
    let applied = connection
        .query_row(
            "SELECT 1 FROM schema_migrations WHERE version = ?1",
            params![version],
            |_| Ok(()),
        )
        .optional()?;

    Ok(applied.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_schema_in_memory() {
        let mut connection = Connection::open_in_memory().expect("打开内存数据库失败");
        configure_connection(&connection).expect("配置数据库失败");
        apply_migrations(&mut connection).expect("应用 migration 失败");
        ensure_default_templates(&connection).expect("写入默认模板失败");

        let count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'templates'",
                [],
                |row| row.get(0),
            )
            .expect("查询模板表失败");

        assert_eq!(count, 1);
    }

    #[test]
    fn migrations_are_idempotent() {
        let mut connection = Connection::open_in_memory().expect("打开内存数据库失败");
        configure_connection(&connection).expect("配置数据库失败");

        apply_migrations(&mut connection).expect("首次 migration 失败");
        apply_migrations(&mut connection).expect("重复 migration 失败");

        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("查询 migration 记录失败");

        assert_eq!(count, 1);
    }

    #[test]
    fn default_template_is_inserted() {
        let mut connection = Connection::open_in_memory().expect("打开内存数据库失败");
        configure_connection(&connection).expect("配置数据库失败");
        apply_migrations(&mut connection).expect("应用 migration 失败");
        ensure_default_templates(&connection).expect("写入默认模板失败");

        let template = get_template(&connection, "asset-50x30")
            .expect("读取模板失败")
            .expect("默认模板不存在");

        assert_eq!(template.name, "固定资产标签 50x30");
    }
}
