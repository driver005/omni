use errors::AppError;
use sea_orm::ConnectionTrait;
use sea_orm::DatabaseConnection;

use crate::sea_error_map::SeaErrorMap;

/// Handle to the control-plane database.
///
/// Owns the SeaORM connection; callers never build their own connection or pool. Obtain one
/// from [`crate::DatabaseBuilder`] and reach the connection through
/// [`Database::connection`].
#[derive(Debug, Clone)]
pub struct Database {
    connection: DatabaseConnection,
}

impl Database {
    pub(crate) fn new(connection: DatabaseConnection) -> Self {
        Self { connection }
    }

    /// The SeaORM connection store implementations query through.
    #[must_use]
    pub fn connection(&self) -> &DatabaseConnection {
        &self.connection
    }

    /// Verifies that a connection can be acquired and used.
    pub async fn connect(&self) -> Result<(), AppError> {
        self.connection
            .execute_unprepared("SELECT 1")
            .await
            .map(|_| ())
            .map_err(|error| SeaErrorMap.map(error))
    }

    /// Applies the embedded migrations from the `migrations` crate.
    ///
    /// The runner lives in `migrations` and records applied versions with checksums in
    /// `_omni_migrations`; no external migration framework is involved.
    pub async fn migrate(&self) -> Result<(), AppError> {
        migrations::Migrator::apply(&self.connection)
            .await
            .map_err(|error| AppError::Storage(error.to_string()))
    }

    /// Readiness probe used by the HTTP health endpoint.
    pub async fn health(&self) -> Result<(), String> {
        self.connect().await.map_err(|error| error.to_string())
    }
}

#[async_trait::async_trait]
impl interfaces::Health for Database {
    async fn check(&self) -> Result<(), String> {
        self.health().await
    }
}
