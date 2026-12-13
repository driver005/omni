use sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbBackend, Statement};

pub mod query;
pub mod repo;

use crate::error::AppError;

/// Opens the SQLite database and applies pending migrations.
///
/// # Errors
///
/// Returns a storage error when the connection or a migration fails.
pub async fn connect(database_url: &str) -> Result<DatabaseConnection, AppError> {
    let connection = Database::connect(database_url).await?;
    connection
        .execute_unprepared("PRAGMA journal_mode = WAL")
        .await?;
    connection
        .execute_unprepared("PRAGMA foreign_keys = ON")
        .await?;
    connection
        .execute_unprepared("PRAGMA busy_timeout = 5000")
        .await?;
    migrate(&connection).await?;
    Ok(connection)
}

/// Applies every embedded migration exactly once.
///
/// # Errors
///
/// Returns a storage error when a script fails; the version and checksum are recorded only after
/// the script succeeds.
pub async fn migrate(connection: &DatabaseConnection) -> Result<(), AppError> {
    connection
        .execute_unprepared(
            "CREATE TABLE IF NOT EXISTS _migrations (\
                 version TEXT PRIMARY KEY, \
                 checksum TEXT NOT NULL, \
                 applied_at TEXT NOT NULL DEFAULT (datetime('now'))\
             )",
        )
        .await?;

    for source in crate::db::migrations::SOURCES {
        let checksum = crate::db::checksum::Checksum::of(source.sql);
        let recorded = connection
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT checksum FROM _migrations WHERE version = ?1",
                [source.version.into()],
            ))
            .await?;
        if let Some(row) = recorded {
            let stored: String = row.try_get_by_index(0)?;
            if stored != checksum {
                return Err(AppError::Parse(format!(
                    "migration {} changed after it was applied",
                    source.version
                )));
            }
            continue;
        }
        connection.execute_unprepared(source.sql).await?;
        connection
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT INTO _migrations (version, checksum) VALUES (?1, ?2)",
                [source.version.into(), checksum.into()],
            ))
            .await?;
        tracing::info!(version = source.version, "applied migration");
    }
    Ok(())
}

/// Embedded migration scripts and their checksums.
pub mod migrations {
    include!(concat!(env!("OUT_DIR"), "/sources.rs"));
}

/// Content checksums for migration drift detection.
pub mod checksum {
    use sha2::{Digest, Sha256};

    /// Lowercase hex SHA-256 of a migration file.
    #[derive(Debug, Clone, Copy, Default)]
    pub struct Checksum;

    impl Checksum {
        /// Hashes the script text.
        #[must_use]
        pub fn of(sql: &str) -> String {
            let mut hasher = Sha256::new();
            hasher.update(sql.as_bytes());
            format!("{:x}", hasher.finalize())
        }
    }
}
