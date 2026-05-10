use std::{fmt, path::Path};

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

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
}

impl fmt::Display for DbError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Sqlite(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(value: rusqlite::Error) -> Self {
        DbError::Sqlite(value)
    }
}

pub fn initialize(database_path: &Path) -> Result<(), DbError> {
    let mut connection = Connection::open(database_path)?;
    configure_connection(&connection)?;
    apply_migrations(&mut connection)
}

fn configure_connection(connection: &Connection) -> Result<(), DbError> {
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.pragma_update(None, "busy_timeout", 5000)?;
    Ok(())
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
}
