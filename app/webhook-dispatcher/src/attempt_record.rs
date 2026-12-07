use errors::AppError;
use sqlx::PgPool;
use uuid::Uuid;

/// One row in `webhook_delivery_attempts`.
///
/// Every attempt is recorded, so a merchant dispute can be answered with the exact number of tries
/// and the classification of each failure. The response body is never stored.
#[derive(Debug, Clone)]
pub struct AttemptRecord {
    delivery_id: Uuid,
    attempt_number: u32,
    status: &'static str,
    error_code: Option<String>,
}

impl AttemptRecord {
    /// Builds an attempt record.
    #[must_use]
    pub fn new(
        delivery_id: Uuid,
        attempt_number: u32,
        status: &'static str,
        error_code: Option<String>,
    ) -> Self {
        Self {
            delivery_id,
            attempt_number,
            status,
            error_code,
        }
    }

    /// Inserts the attempt row.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the insert fails.
    pub async fn record(&self, pool: &PgPool) -> Result<(), AppError> {
        sqlx::query(INSERT_SQL)
            .bind(Uuid::now_v7())
            .bind(self.delivery_id)
            .bind(i32::try_from(self.attempt_number).unwrap_or(i32::MAX))
            .bind(self.status)
            .bind(self.error_code.as_deref())
            .execute(pool)
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;
        Ok(())
    }
}

const INSERT_SQL: &str = "\
INSERT INTO webhook_delivery_attempts (
    id, delivery_id, attempt_number, status, error_code
) VALUES ($1, $2, $3, $4, $5)";
