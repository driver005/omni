use errors::AppError;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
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
    pub async fn record(&self, connection: &DatabaseConnection) -> Result<(), AppError> {
        connection
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                INSERT_SQL,
                [
                    Uuid::now_v7().into(),
                    self.delivery_id.into(),
                    i32::try_from(self.attempt_number)
                        .unwrap_or(i32::MAX)
                        .into(),
                    self.status.into(),
                    self.error_code.as_deref().into(),
                ],
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;
        Ok(())
    }
}

const INSERT_SQL: &str = "\
INSERT INTO webhook_delivery_attempts (
    id, delivery_id, attempt_number, status, error_code
) VALUES ($1, $2, $3, $4, $5)";
