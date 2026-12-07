use std::sync::Arc;

use chrono::{DateTime, Utc};
use contracts::StartWorkflow;
use database::{Database, PgWorkflowStore, SeaErrorMap, WorkflowStore};
use errors::AppError;
use interfaces::{Clock, IdGenerator};
use orchestrator::Engine;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use uuid::Uuid;

use crate::connector_workflow::ConnectorWorkflow;
use crate::payout_view::PayoutView;

/// Blind payouts surface: create, read and cancel over opaque ciphertext.
///
/// Creation and cancellation both run as `<connector>.payout` and `<connector>.payout_cancel`
/// workflows; the provider result is sealed to the requester, so the server never reads the
/// destination, the amount or the provider state.
pub struct PayoutApi {
    database: Database,
    engine: Arc<Engine>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
}

impl PayoutApi {
    /// Builds the surface over the database, engine, id source and clock.
    #[must_use]
    pub fn new(
        database: Database,
        engine: Arc<Engine>,
        ids: Arc<dyn IdGenerator>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            database,
            engine,
            ids,
            clock,
        }
    }

    /// Creates a payout and starts its connector workflow.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for invalid input and a storage error when the insert fails.
    pub async fn create(&self, request: payments::CreatePayout) -> Result<PayoutView, AppError> {
        request.validate()?;
        let payout_id = Uuid::parse_str(&self.ids.next_id()).map_err(AppError::internal)?;
        let workflow_name = format!("{}-payout", payout_id);
        let execution_id = self
            .start(
                &workflow_name,
                &format!("{}.payout", request.connector_id),
                &request.payload_ciphertext,
                &request.payload_key_id,
                &request.result_key_id,
            )
            .await?;
        let now = self.now()?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                INSERT_PAYOUT_SQL,
                [
                    payout_id.into(),
                    request.merchant_id.into(),
                    request.connector_id.as_str().into(),
                    request.result_key_id.as_str().into(),
                    request.payload_ciphertext.as_str().into(),
                    execution_id.into(),
                    now.into(),
                ],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        self.load(payout_id).await
    }

    /// Loads one payout.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a malformed id and not-found when no row matches.
    pub async fn get(&self, id: &str) -> Result<PayoutView, AppError> {
        let payout_id = Uuid::parse_str(id)
            .map_err(|error| AppError::bad_request(format!("invalid payout id: {error}")))?;
        self.load(payout_id).await
    }

    /// Cancels a payout through its connector.
    ///
    /// Cancelling a payout that is already canceled is an idempotent success.
    ///
    /// # Errors
    ///
    /// Returns a conflict when the payout already succeeded or was reversed.
    pub async fn cancel(
        &self,
        id: &str,
        request: payments::CancelPayout,
    ) -> Result<PayoutView, AppError> {
        request.validate()?;
        let payout_id = Uuid::parse_str(id)
            .map_err(|error| AppError::bad_request(format!("invalid payout id: {error}")))?;
        if request.payout_id != payout_id {
            return Err(AppError::bad_request(
                "payout_id does not match the requested payout",
            ));
        }
        let current = self.load(payout_id).await?;
        if current.status == STATUS_CANCELED {
            return Ok(current);
        }
        if matches!(current.status.as_str(), "succeeded" | "reversed" | "failed") {
            return Err(AppError::conflict(format!(
                "cannot cancel a payout in status {}",
                current.status
            )));
        }
        if current.connector_id.is_empty() {
            return Err(AppError::conflict("payout has no connector to cancel"));
        }
        let workflow_name = format!("{}-payout-cancel", payout_id);
        let execution_id = self
            .start(
                &workflow_name,
                &format!("{}.payout_cancel", current.connector_id),
                &request.payload_ciphertext,
                &request.payload_key_id,
                &self.result_key_id(payout_id).await?,
            )
            .await?;
        let now = self.now()?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                UPDATE_CANCEL_SQL,
                [payout_id.into(), execution_id.into(), now.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        self.load(payout_id).await
    }

    async fn result_key_id(&self, payout_id: Uuid) -> Result<String, AppError> {
        let row = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT result_key_id FROM payouts WHERE id = $1",
                [payout_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?
            .ok_or_else(|| AppError::not_found("row not found"))?;
        row.try_get::<String>("", "result_key_id")
            .map_err(|error| SeaErrorMap.map(error))
    }

    async fn load(&self, payout_id: Uuid) -> Result<PayoutView, AppError> {
        let row = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SELECT_PAYOUT_SQL,
                [payout_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        let Some(row) = row else {
            return Err(AppError::not_found("payout not found"));
        };
        Ok(PayoutView {
            id: row
                .try_get::<Uuid>("", "id")
                .map_err(|error| SeaErrorMap.map(error))?
                .to_string(),
            merchant_id: row
                .try_get::<Uuid>("", "merchant_id")
                .map_err(|error| SeaErrorMap.map(error))?
                .to_string(),
            status: row
                .try_get("", "status")
                .map_err(|error| SeaErrorMap.map(error))?,
            connector_id: row
                .try_get("", "connector_id")
                .map_err(|error| SeaErrorMap.map(error))?,
            workflow_execution_id: row
                .try_get::<Option<Uuid>>("", "workflow_execution_id")
                .map_err(|error| SeaErrorMap.map(error))?
                .map(|id| id.to_string()),
            cancel_execution_id: row
                .try_get::<Option<Uuid>>("", "cancel_execution_id")
                .map_err(|error| SeaErrorMap.map(error))?
                .map(|id| id.to_string()),
            created_at: row
                .try_get("", "created_at")
                .map_err(|error| SeaErrorMap.map(error))?,
            updated_at: row
                .try_get("", "updated_at")
                .map_err(|error| SeaErrorMap.map(error))?,
            canceled_at: row
                .try_get("", "canceled_at")
                .map_err(|error| SeaErrorMap.map(error))?,
        })
    }

    async fn start(
        &self,
        workflow_name: &str,
        task_type: &str,
        payload: &str,
        payload_key_id: &str,
        result_key_id: &str,
    ) -> Result<Uuid, AppError> {
        let definition = ConnectorWorkflow::definition(workflow_name, task_type, result_key_id);
        PgWorkflowStore::new(self.database.clone())
            .upsert_definition(&definition)
            .await?;
        let execution = self
            .engine
            .start_workflow(&StartWorkflow {
                name: workflow_name.to_owned(),
                version: 1,
                input_ciphertext: payload.to_owned(),
                input_key_id: payload_key_id.to_owned(),
                recipient_key_id: result_key_id.to_owned(),
            })
            .await?;
        Uuid::parse_str(&execution)
            .map_err(|error| AppError::internal(format!("invalid execution id: {error}")))
    }

    fn now(&self) -> Result<DateTime<Utc>, AppError> {
        DateTime::from_timestamp_millis(self.clock.now_millis())
            .ok_or_else(|| AppError::internal("clock out of range"))
    }
}

const STATUS_CANCELED: &str = "canceled";

const INSERT_PAYOUT_SQL: &str = "\
INSERT INTO payouts (
    id, merchant_id, status, connector_id, result_key_id,
    amount_ciphertext, currency_ciphertext, workflow_execution_id, created_at, updated_at
) VALUES ($1, $2, 'processing', $3, $4, $5, '', $6, $7, $7)";

const SELECT_PAYOUT_SQL: &str = "\
SELECT id, merchant_id, status, connector_id, workflow_execution_id, cancel_execution_id,
       created_at, updated_at, canceled_at
FROM payouts
WHERE id = $1";

const UPDATE_CANCEL_SQL: &str = "\
UPDATE payouts
SET status = CASE
        WHEN status IN ('succeeded', 'canceled', 'reversed', 'failed') THEN status
        ELSE 'processing'
    END,
    cancel_execution_id = $2,
    updated_at = $3
WHERE id = $1";

#[cfg(test)]
mod tests {
    use super::{INSERT_PAYOUT_SQL, SELECT_PAYOUT_SQL, UPDATE_CANCEL_SQL};

    #[test]
    fn create_starts_in_processing_with_sealed_amount() {
        assert!(INSERT_PAYOUT_SQL.contains("'processing'"));
        assert!(INSERT_PAYOUT_SQL.contains("amount_ciphertext"));
        assert!(!INSERT_PAYOUT_SQL.contains("destination"));
    }

    #[test]
    fn projection_never_selects_ciphertext() {
        for forbidden in [
            "amount_ciphertext",
            "currency_ciphertext",
            "destination_ciphertext",
            "description_ciphertext",
            "metadata_ciphertext",
        ] {
            assert!(!SELECT_PAYOUT_SQL.contains(forbidden), "leaks {forbidden}");
        }
    }

    #[test]
    fn cancel_links_its_execution() {
        assert!(UPDATE_CANCEL_SQL.contains("cancel_execution_id = $2"));
        assert!(UPDATE_CANCEL_SQL.contains("THEN status"));
        assert!(!UPDATE_CANCEL_SQL.contains("canceled_at"));
    }
}
