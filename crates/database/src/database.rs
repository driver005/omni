use errors::AppError;
use sqlx::PgPool;

use crate::sql_error_map::SqlErrorMap;

/// Handle to the control-plane database.
///
/// Owns the pool; callers never touch `sqlx` directly. Obtain one from
/// [`crate::DatabaseBuilder`].
#[derive(Debug, Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// The underlying pool, for store implementations inside this crate.
    #[must_use]
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Verifies that a connection can be acquired and used.
    pub async fn connect(&self) -> Result<(), AppError> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(|error| SqlErrorMap.map(error))
    }

    /// Applies the embedded migrations from the `migrations` crate.
    pub async fn migrate(&self) -> Result<(), AppError> {
        migrations::MIGRATOR
            .run(&self.pool)
            .await
            .map_err(|error| AppError::Storage(format!("migration failed: {error}")))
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
