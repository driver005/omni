use async_trait::async_trait;
use contracts::PreKeyBundle;
use errors::AppError;
use sea_orm::ConnectionTrait;
use sea_orm::DatabaseConnection;
use sea_orm::DbBackend;
use sea_orm::DbErr;
use sea_orm::QueryResult;
use sea_orm::Statement;
use sea_orm::Value;

use crate::database::Database;
use crate::key_store::KeyStore;
use crate::sea_error_map::SeaErrorMap;

const UPSERT_BUNDLE_SQL: &str = "\
INSERT INTO key_bundles (key_id, client_id, identity_key, signed_prekey, prekey_signature, one_time_prekey, created_at, updated_at)
VALUES ($1, NULL, $2, $3, $4, $5, now(), now())
ON CONFLICT (key_id)
DO UPDATE SET
    identity_key = EXCLUDED.identity_key,
    signed_prekey = EXCLUDED.signed_prekey,
    prekey_signature = EXCLUDED.prekey_signature,
    one_time_prekey = EXCLUDED.one_time_prekey,
    updated_at = now()";

const SELECT_BUNDLE_SQL: &str = "\
SELECT key_id, identity_key, signed_prekey, prekey_signature, one_time_prekey
FROM key_bundles
WHERE key_id = $1";

const DELETE_ONE_TIME_PREKEY_SQL: &str = "\
UPDATE key_bundles
SET one_time_prekey = NULL, updated_at = now()
WHERE key_id = $1 AND one_time_prekey IS NOT NULL";

/// PostgreSQL-backed [`KeyStore`].
#[derive(Debug, Clone)]
pub struct PgKeyStore {
    database: Database,
}

impl PgKeyStore {
    /// Wraps a database handle.
    #[must_use]
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    /// The wrapped handle.
    #[must_use]
    pub fn database(&self) -> &Database {
        &self.database
    }

    fn connection(&self) -> &DatabaseConnection {
        self.database.connection()
    }

    fn error(&self, error: DbErr) -> AppError {
        SeaErrorMap.map(error)
    }

    fn to_contract(&self, row: &QueryResult) -> Result<PreKeyBundle, AppError> {
        let key_id: String = row
            .try_get_by_index(0)
            .map_err(|error| self.error(error))?;
        let identity_key: String = row
            .try_get_by_index(1)
            .map_err(|error| self.error(error))?;
        let signed_prekey: String = row
            .try_get_by_index(2)
            .map_err(|error| self.error(error))?;
        let prekey_signature: String = row
            .try_get_by_index(3)
            .map_err(|error| self.error(error))?;
        let one_time_prekey: Option<String> = row
            .try_get_by_index(4)
            .map_err(|error| self.error(error))?;
        Ok(PreKeyBundle {
            key_id,
            identity_key,
            signed_prekey,
            prekey_signature,
            one_time_prekey,
        })
    }
}

#[async_trait]
impl KeyStore for PgKeyStore {
    async fn upsert_bundle(&self, bundle: &PreKeyBundle) -> Result<(), AppError> {
        let values: Vec<Value> = vec![
            bundle.key_id.clone().into(),
            bundle.identity_key.clone().into(),
            bundle.signed_prekey.clone().into(),
            bundle.prekey_signature.clone().into(),
            bundle.one_time_prekey.clone().into(),
        ];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, UPSERT_BUNDLE_SQL, values);
        self.connection()
            .execute(statement)
            .await
            .map(|_| ())
            .map_err(|error| self.error(error))
    }

    async fn bundle_for(&self, key_id: &str) -> Result<PreKeyBundle, AppError> {
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            SELECT_BUNDLE_SQL,
            vec![key_id.to_owned().into()],
        );
        let row = self
            .connection()
            .query_one(statement)
            .await
            .map_err(|error| self.error(error))?;
        match row {
            Some(row) => self.to_contract(&row),
            None => Err(AppError::not_found("key bundle not found")),
        }
    }

    async fn delete_one_time_prekey(&self, key_id: &str) -> Result<bool, AppError> {
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            DELETE_ONE_TIME_PREKEY_SQL,
            vec![key_id.to_owned().into()],
        );
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(result.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::DELETE_ONE_TIME_PREKEY_SQL;
    use super::SELECT_BUNDLE_SQL;
    use super::UPSERT_BUNDLE_SQL;

    #[test]
    fn upsert_replaces_by_key_id() {
        assert!(UPSERT_BUNDLE_SQL.contains("ON CONFLICT (key_id)"));
        assert!(UPSERT_BUNDLE_SQL.contains("one_time_prekey = EXCLUDED.one_time_prekey"));
    }

    #[test]
    fn bundle_lookup_returns_only_public_material() {
        assert!(SELECT_BUNDLE_SQL.contains("identity_key"));
        assert!(SELECT_BUNDLE_SQL.contains("signed_prekey"));
        assert!(SELECT_BUNDLE_SQL.contains("prekey_signature"));
    }

    #[test]
    fn one_time_prekey_delete_is_idempotent_at_the_sql_level() {
        assert!(DELETE_ONE_TIME_PREKEY_SQL.contains("one_time_prekey IS NOT NULL"));
        assert!(DELETE_ONE_TIME_PREKEY_SQL.contains("one_time_prekey = NULL"));
    }
}
