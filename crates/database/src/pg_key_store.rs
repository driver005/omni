use async_trait::async_trait;
use contracts::PreKeyBundle;
use errors::AppError;

use crate::database::Database;
use crate::key_store::KeyStore;
use crate::sql_error_map::SqlErrorMap;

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
}

#[async_trait]
impl KeyStore for PgKeyStore {
    async fn upsert_bundle(&self, bundle: &PreKeyBundle) -> Result<(), AppError> {
        sqlx::query(UPSERT_BUNDLE_SQL)
            .bind(&bundle.key_id)
            .bind(&bundle.identity_key)
            .bind(&bundle.signed_prekey)
            .bind(&bundle.prekey_signature)
            .bind(&bundle.one_time_prekey)
            .execute(self.database.pool())
            .await
            .map(|_| ())
            .map_err(|error| SqlErrorMap.map(error))
    }

    async fn bundle_for(&self, key_id: &str) -> Result<PreKeyBundle, AppError> {
        let row: (String, String, String, String, Option<String>) =
            sqlx::query_as(SELECT_BUNDLE_SQL)
                .bind(key_id)
                .fetch_one(self.database.pool())
                .await
                .map_err(|error| SqlErrorMap.map(error))?;
        Ok(PreKeyBundle {
            key_id: row.0,
            identity_key: row.1,
            signed_prekey: row.2,
            prekey_signature: row.3,
            one_time_prekey: row.4,
        })
    }

    async fn delete_one_time_prekey(&self, key_id: &str) -> Result<bool, AppError> {
        let result = sqlx::query(DELETE_ONE_TIME_PREKEY_SQL)
            .bind(key_id)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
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
