use sea_orm::ConnectionTrait;
use sea_orm::DatabaseConnection;
use sea_orm::DbBackend;
use sea_orm::Statement;
use sea_orm::TransactionTrait;

use crate::checksum::Checksum;
use crate::migration_error::MigrationError;

/// Bookkeeping table that records applied migration versions.
const CREATE_TABLE_SQL: &str = "\
CREATE TABLE IF NOT EXISTS _omni_migrations (
    version    TEXT        PRIMARY KEY,
    checksum   TEXT        NOT NULL,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT now()
)";

/// Looks up the checksum recorded for one version.
const SELECT_CHECKSUM_SQL: &str = "SELECT checksum FROM _omni_migrations WHERE version = $1";

/// Records one successfully applied version.
const RECORD_SQL: &str = "INSERT INTO _omni_migrations (version, checksum) VALUES ($1, $2)";

/// Returns the legacy sqlx bookkeeping table when it exists.
const LEGACY_TABLE_SQL: &str = "SELECT to_regclass('_sqlx_migrations')::text";

/// Counts rows in the current bookkeeping table.
const COUNT_SQL: &str = "SELECT count(*) FROM _omni_migrations";

/// Lists versions recorded by the legacy migrator.
const LEGACY_VERSIONS_SQL: &str = "SELECT version FROM _sqlx_migrations";

/// Applies the embedded migration set to a SeaORM connection.
///
/// Each script runs in its own transaction: PostgreSQL has transactional DDL, so a failed
/// migration leaves the schema untouched. Applied versions are recorded with their content
/// checksum; re-running skips matching versions and fails when a file changed after it was
/// applied.
#[derive(Debug, Default, Clone, Copy)]
pub struct Migrator;

impl Migrator {
    /// Creates the runner.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Applies every pending migration in version order.
    pub async fn apply(connection: &DatabaseConnection) -> Result<(), MigrationError> {
        Self::ensure_table(connection).await?;
        Self::adopt_legacy(connection).await?;
        for source in crate::SOURCES {
            Self::apply_source(connection, source).await?;
        }
        Ok(())
    }

    /// Adopts a database migrated by the previous sqlx runner.
    ///
    /// The first deployment of this migrator lands on a schema that already ran every script under
    /// `_sqlx_migrations`. Without this step every file would be re-applied and fail on existing
    /// tables. Adoption only runs when the new table is empty and the legacy table is present; it
    /// records the current file checksums so later edits are still detected.
    async fn adopt_legacy(connection: &DatabaseConnection) -> Result<(), MigrationError> {
        let legacy = connection
            .query_one(Statement::from_string(
                DbBackend::Postgres,
                LEGACY_TABLE_SQL.to_owned(),
            ))
            .await?;
        let Some(legacy) = legacy else {
            return Ok(());
        };
        if legacy.try_get_by_index::<Option<String>>(0)?.is_none() {
            return Ok(());
        }
        let applied = connection
            .query_one(Statement::from_string(
                DbBackend::Postgres,
                COUNT_SQL.to_owned(),
            ))
            .await?
            .map(|row| row.try_get_by_index::<i64>(0))
            .transpose()?
            .unwrap_or(0);
        if applied > 0 {
            return Ok(());
        }
        let rows = connection
            .query_all(Statement::from_string(
                DbBackend::Postgres,
                LEGACY_VERSIONS_SQL.to_owned(),
            ))
            .await?;
        let mut versions = std::collections::BTreeSet::new();
        for row in rows {
            versions.insert(row.try_get_by_index::<i64>(0)?);
        }
        if versions.is_empty() {
            return Ok(());
        }
        let transaction = connection.begin().await?;
        for source in crate::SOURCES {
            let Ok(number) = source
                .version
                .split('_')
                .next()
                .unwrap_or_default()
                .parse::<i64>()
            else {
                continue;
            };
            if !versions.contains(&number) {
                continue;
            }
            let checksum = Checksum::of(source.sql);
            transaction
                .execute(Statement::from_sql_and_values(
                    DbBackend::Postgres,
                    RECORD_SQL,
                    [source.version.to_owned().into(), checksum.into()],
                ))
                .await?;
        }
        transaction.commit().await?;
        Ok(())
    }

    async fn ensure_table(connection: &DatabaseConnection) -> Result<(), MigrationError> {
        connection.execute_unprepared(CREATE_TABLE_SQL).await?;
        Ok(())
    }

    async fn apply_source(
        connection: &DatabaseConnection,
        source: &crate::Source,
    ) -> Result<(), MigrationError> {
        let current = Checksum::of(source.sql);
        match Self::recorded_checksum(connection, source.version).await? {
            Some(recorded) if recorded == current => Ok(()),
            Some(recorded) => Err(MigrationError::ChecksumMismatch {
                version: source.version.to_owned(),
                recorded,
                current,
            }),
            None => Self::apply_new(connection, source, &current).await,
        }
    }

    async fn recorded_checksum(
        connection: &DatabaseConnection,
        version: &str,
    ) -> Result<Option<String>, MigrationError> {
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            SELECT_CHECKSUM_SQL,
            [version.to_owned().into()],
        );
        let row = connection.query_one(statement).await?;
        match row {
            Some(row) => Ok(Some(row.try_get_by_index::<String>(0)?)),
            None => Ok(None),
        }
    }

    async fn apply_new(
        connection: &DatabaseConnection,
        source: &crate::Source,
        checksum: &str,
    ) -> Result<(), MigrationError> {
        let transaction = connection.begin().await?;
        if let Err(error) = transaction.execute_unprepared(source.sql).await {
            transaction.rollback().await?;
            return Err(error.into());
        }
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            RECORD_SQL,
            [source.version.to_owned().into(), checksum.to_owned().into()],
        );
        if let Err(error) = transaction.execute(statement).await {
            transaction.rollback().await?;
            return Err(error.into());
        }
        transaction.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::CREATE_TABLE_SQL;
    use super::Migrator;

    #[test]
    fn bookkeeping_table_has_version_checksum_and_timestamp() {
        assert!(CREATE_TABLE_SQL.contains("_omni_migrations"));
        assert!(CREATE_TABLE_SQL.contains("version"));
        assert!(CREATE_TABLE_SQL.contains("checksum"));
        assert!(CREATE_TABLE_SQL.contains("applied_at"));
    }

    #[test]
    fn embedded_sources_are_sorted_and_non_empty() {
        assert!(!crate::SOURCES.is_empty());
        let mut previous = "";
        for source in crate::SOURCES {
            assert!(source.version > previous, "sources must be sorted");
            assert!(!source.sql.is_empty());
            previous = source.version;
        }
    }

    #[test]
    fn migrator_is_constructible() {
        let _ = Migrator::new();
    }
}
