use errors::AppError;
use outbox::OutboxEvent;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use uuid::Uuid;

/// One row in `merchant_webhook_deliveries`.
///
/// The row is opened before the first attempt and settled once, so the delivery history shows the
/// event, the merchant, the endpoint and the final status even when every attempt failed.
#[derive(Debug, Clone, Copy)]
pub struct DeliveryRecord {
    id: Uuid,
}

impl DeliveryRecord {
    /// Opens or reopens the delivery row for this event and endpoint.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the insert fails.
    pub async fn open(
        connection: &DatabaseConnection,
        merchant_id: Uuid,
        endpoint_id: Option<Uuid>,
        event: &OutboxEvent,
    ) -> Result<Self, AppError> {
        let id = connection
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                OPEN_SQL,
                [
                    Uuid::now_v7().into(),
                    merchant_id.into(),
                    endpoint_id.into(),
                    event.event_id().into(),
                    event.event_type().into(),
                    event.payload().into(),
                ],
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?
            .ok_or_else(|| AppError::Storage("delivery row was not returned".to_owned()))?
            .try_get::<Uuid>("", "id")
            .map_err(|error| AppError::Storage(error.to_string()))?;
        Ok(Self { id })
    }

    /// Delivery id.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Records the attempt count and the last error code without settling the row.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the update fails.
    pub async fn progress(
        &self,
        connection: &DatabaseConnection,
        attempts: u32,
        error: Option<&str>,
    ) -> Result<(), AppError> {
        connection
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                PROGRESS_SQL,
                [
                    self.id.into(),
                    i32::try_from(attempts).unwrap_or(i32::MAX).into(),
                    error.into(),
                ],
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;
        Ok(())
    }

    /// Settles the row with a terminal status.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the update fails.
    pub async fn settle(
        &self,
        connection: &DatabaseConnection,
        status: &str,
        attempts: u32,
        error: Option<&str>,
    ) -> Result<(), AppError> {
        connection
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SETTLE_SQL,
                [
                    self.id.into(),
                    status.into(),
                    i32::try_from(attempts).unwrap_or(i32::MAX).into(),
                    error.into(),
                ],
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;
        Ok(())
    }
}

const OPEN_SQL: &str = "\
INSERT INTO merchant_webhook_deliveries (
    id, merchant_id, webhook_endpoint_id, event_id, event_type, status,
    payload_ciphertext, attempt_count
) VALUES ($1, $2, $3, $4, $5, 'in_progress', $6, 0)
ON CONFLICT (webhook_endpoint_id, event_id) DO UPDATE
SET status = 'in_progress', updated_at = now()
RETURNING id";

const PROGRESS_SQL: &str = "\
UPDATE merchant_webhook_deliveries
SET attempt_count = $2, last_error_code = $3, updated_at = now()
WHERE id = $1";

const SETTLE_SQL: &str = "\
UPDATE merchant_webhook_deliveries
SET status = $2,
    attempt_count = $3,
    last_error_code = $4,
    delivered_at = CASE WHEN $2 = 'succeeded' THEN now() ELSE delivered_at END,
    updated_at = now()
WHERE id = $1";
