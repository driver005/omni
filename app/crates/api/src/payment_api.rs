use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};
use contracts::StartWorkflow;
use database::{Database, PgWorkflowStore, SeaErrorMap, WorkflowStore};
use errors::AppError;
use interfaces::{Clock, IdGenerator};
use orchestrator::Engine;
use outbox::{OutboxEvent, OutboxStore};
use sea_orm::{ConnectionTrait, DbBackend, QueryResult, Statement, TransactionTrait};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::connector_workflow::ConnectorWorkflow;
use crate::payment_api_config::PaymentApiConfig;
use crate::payment_attempt_view::PaymentAttemptView;
use crate::payment_row::PaymentRow;
use crate::payment_view::PaymentView;
use crate::refund_view::RefundView;

const STATUS_REQUIRES_CONFIRMATION: &str = "requires_confirmation";
const STATUS_PROCESSING: &str = "processing";
const STATUS_REQUIRES_CAPTURE: &str = "requires_capture";
const STATUS_SUCCEEDED: &str = "succeeded";
const STATUS_REFUND_PENDING: &str = "pending";
const OPERATION_CREATE: &str = "payment.create";

const INSERT_PAYMENT_SQL: &str = "\
INSERT INTO payment_intents (
    id, merchant_id, status, client_secret_hash,
    amount_ciphertext, currency_ciphertext,
    payload_ciphertext, payload_key_id, result_key_id, connector_id,
    attempt_count, created_at, updated_at
) VALUES ($1, $2, $3, $4, $5, '', $5, $6, $7, $10, 0, $8, $9)";

const INSERT_IDEMPOTENCY_SQL: &str = "\
INSERT INTO idempotency_keys (
    id, merchant_id, operation, idempotency_key, request_fingerprint, status, created_at, expires_at
) VALUES ($1, $2, $3, $4, $5, 'in_progress', $6, $7)";

const SELECT_PAYMENT_SQL: &str = "\
SELECT id, merchant_id, status, attempt_count, result_key_id,
       connector_id, workflow_execution_id, capture_execution_id, void_execution_id,
       sync_execution_id, created_at, updated_at
FROM payment_intents
WHERE id = $1";

const UPDATE_CONFIRM_SQL: &str = "\
UPDATE payment_intents
SET status = $2,
    workflow_execution_id = $3,
    attempt_count = attempt_count + 1,
    updated_at = $4
WHERE id = $1";

const SELECT_TASK_SQL: &str = "\
SELECT task_type, workflow_execution_id FROM task_instances WHERE id = $1";

const UPDATE_AUTHORIZE_SQL: &str = "\
UPDATE payment_intents
SET status = 'requires_capture', updated_at = now()
WHERE status = 'processing' AND workflow_execution_id = $1
RETURNING id";

const UPDATE_CAPTURE_SUCCESS_SQL: &str = "\
UPDATE payment_intents
SET status = 'succeeded', updated_at = now()
WHERE status = 'processing' AND capture_execution_id = $1
RETURNING id";

const UPDATE_VOID_SUCCESS_SQL: &str = "\
UPDATE payment_intents
SET status = 'canceled', updated_at = now()
WHERE status = 'processing' AND void_execution_id = $1
RETURNING id";

const UPDATE_REFUND_SUCCESS_SQL: &str = "\
UPDATE refunds
SET status = 'succeeded', succeeded_at = now(), updated_at = now()
WHERE workflow_execution_id = $1
RETURNING id";

const UPDATE_CAPTURE_SQL: &str = "\
UPDATE payment_intents
SET status = 'processing', capture_execution_id = $2, updated_at = $3
WHERE id = $1";

const UPDATE_VOID_SQL: &str = "\
UPDATE payment_intents
SET status = 'processing', void_execution_id = $2, updated_at = $3
WHERE id = $1";

const INSERT_ATTEMPT_SQL: &str = "\
INSERT INTO payment_attempts (
    id, payment_intent_id, merchant_id, connector, attempt_index, status,
    amount_ciphertext, currency_ciphertext, created_at, updated_at
)
SELECT $1, id, merchant_id, connector_id, $2, 'started',
       amount_ciphertext, currency_ciphertext, $3, $3
FROM payment_intents
WHERE id = $4";

const SELECT_ATTEMPTS_SQL: &str = "\
SELECT id, connector, attempt_index, status, provider_reference, error_code, latency_ms,
       created_at, updated_at, authorized_at, captured_at, voided_at
FROM payment_attempts
WHERE payment_intent_id = $1
ORDER BY attempt_index";

const MARK_ATTEMPT_SQL: &str = "\
UPDATE payment_attempts
SET status = $2,
    authorized_at = CASE WHEN $2 = 'authorized' THEN now() ELSE authorized_at END,
    captured_at = CASE WHEN $2 = 'captured' THEN now() ELSE captured_at END,
    voided_at = CASE WHEN $2 = 'voided' THEN now() ELSE voided_at END,
    updated_at = now()
WHERE id = (
    SELECT id FROM payment_attempts
    WHERE payment_intent_id = $1
    ORDER BY attempt_index DESC
    LIMIT 1
)";

const UPDATE_PAYOUT_SQL: &str = "\
UPDATE payouts
SET status = CASE WHEN status = 'canceled' THEN status ELSE 'pending' END,
    updated_at = now()
WHERE workflow_execution_id = $1
RETURNING id";

const UPDATE_PAYOUT_CANCEL_SQL: &str = "\
UPDATE payouts
SET status = 'canceled', canceled_at = now(), updated_at = now()
WHERE cancel_execution_id = $1
RETURNING id";

const SELECT_REFUND_SYNC_SQL: &str = "\
SELECT id, status, connector_id, result_key_id
FROM refunds
WHERE id = $1";

const UPDATE_REFUND_SYNC_SQL: &str = "\
UPDATE refunds
SET sync_execution_id = $2, updated_at = $3
WHERE id = $1";

const UPDATE_SYNC_SQL: &str = "\
UPDATE payment_intents
SET sync_execution_id = $2, updated_at = $3
WHERE id = $1";

const INSERT_REFUND_WORKFLOW_SQL: &str = "\
INSERT INTO refunds (
    id, merchant_id, payment_intent_id, status,
    amount_ciphertext, currency_ciphertext, result_key_id, connector_id,
    workflow_execution_id, created_at, updated_at
) VALUES ($1, $2, $3, 'pending', $4, '', $5, $6, $7, $8, $8)";

const SELECT_REFUND_SQL: &str = "\
SELECT id, payment_intent_id, status, workflow_execution_id, sync_execution_id,
       created_at, updated_at
FROM refunds
WHERE id = $1";

/// Blind payments surface: lifecycle transitions over opaque ciphertext.
///
/// The service never reads, logs or returns payload bytes. It stores sealed blobs with
/// their key ids, starts the configured orchestrator workflow on confirm, and exposes
/// only routing metadata through [`PaymentView`].
pub struct PaymentApi {
    database: Database,
    engine: Arc<Engine>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    config: PaymentApiConfig,
    outbox: Option<Arc<dyn OutboxStore>>,
}

impl PaymentApi {
    /// Builds the surface over the database, engine, id source, clock and config.
    #[must_use]
    pub fn new(
        database: Database,
        engine: Arc<Engine>,
        ids: Arc<dyn IdGenerator>,
        clock: Arc<dyn Clock>,
        config: PaymentApiConfig,
    ) -> Self {
        Self {
            database,
            engine,
            ids,
            clock,
            config,
            outbox: None,
        }
    }

    /// Attaches the transactional outbox used to announce lifecycle transitions.
    #[must_use]
    pub fn with_outbox(mut self, outbox: Arc<dyn OutboxStore>) -> Self {
        self.outbox = Some(outbox);
        self
    }

    /// Creates a payment intent in `requires_confirmation` and records the idempotency key.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the request fails validation, and a conflict when
    /// the merchant already used the idempotency key for a create.
    pub async fn create(&self, request: payments::CreatePayment) -> Result<PaymentView, AppError> {
        request.validate()?;
        let payment_id = Uuid::parse_str(&self.ids.next_id()).map_err(AppError::internal)?;
        let client_secret_hash = self.hash(&self.ids.next_id());
        let now = self.now()?;
        let expires_at = now + Duration::seconds(self.config.idempotency_ttl_seconds);
        let fingerprint = self.hash(&format!(
            "{}:{}:{}",
            request.merchant_id, request.idempotency_key, request.payload_ciphertext
        ));

        let transaction = self
            .database
            .connection()
            .begin()
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        transaction
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                INSERT_IDEMPOTENCY_SQL,
                [
                    Uuid::parse_str(&self.ids.next_id())
                        .map_err(AppError::internal)?
                        .into(),
                    request.merchant_id.into(),
                    OPERATION_CREATE.into(),
                    request.idempotency_key.as_str().into(),
                    fingerprint.as_str().into(),
                    now.into(),
                    expires_at.into(),
                ],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        transaction
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                INSERT_PAYMENT_SQL,
                [
                    payment_id.into(),
                    request.merchant_id.into(),
                    STATUS_REQUIRES_CONFIRMATION.into(),
                    client_secret_hash.as_str().into(),
                    request.payload_ciphertext.as_str().into(),
                    request.payload_key_id.as_str().into(),
                    request.result_key_id.as_str().into(),
                    now.into(),
                    now.into(),
                    request.connector_id.as_str().into(),
                ],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        transaction
            .commit()
            .await
            .map_err(|error| SeaErrorMap.map(error))?;

        Ok(PaymentView {
            id: payment_id.to_string(),
            merchant_id: request.merchant_id.to_string(),
            status: STATUS_REQUIRES_CONFIRMATION.to_owned(),
            attempt_count: 0,
            workflow_execution_id: None,
            sync_execution_id: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Loads one payment intent.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a malformed id and not-found when no row matches.
    pub async fn get(&self, id: &str) -> Result<PaymentView, AppError> {
        Ok(self.load(id).await?.into_view())
    }

    /// Moves a `requires_confirmation` intent to `processing` and starts its workflow.
    ///
    /// # Errors
    ///
    /// Returns a conflict when the intent is not awaiting confirmation, and a storage
    /// error when the workflow definition is missing.
    pub async fn confirm(
        &self,
        id: &str,
        request: payments::ConfirmPayment,
    ) -> Result<PaymentView, AppError> {
        request.validate()?;
        let payment_id = self.parse_id(id)?;
        if request.payment_id != payment_id {
            return Err(AppError::bad_request(
                "payment_id does not match the requested payment",
            ));
        }
        let mut row = self.load(id).await?;
        self.ensure_confirm_allowed(&row.status)?;
        let execution_id = self
            .engine
            .start_workflow(&StartWorkflow {
                name: self.config.workflow_name.clone(),
                version: self.config.workflow_version,
                input_ciphertext: request.payload_ciphertext,
                input_key_id: request.payload_key_id,
                recipient_key_id: row.result_key_id.clone(),
            })
            .await?;
        let execution_id = Uuid::parse_str(&execution_id)
            .map_err(|error| AppError::internal(format!("invalid execution id: {error}")))?;
        let now = self.now()?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                UPDATE_CONFIRM_SQL,
                [
                    row.id.into(),
                    STATUS_PROCESSING.into(),
                    execution_id.into(),
                    now.into(),
                ],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        row.status = STATUS_PROCESSING.to_owned();
        row.workflow_execution_id = Some(execution_id);
        row.attempt_count += 1;
        row.updated_at = now;
        self.record_attempt(&row).await?;
        Ok(row.into_view())
    }

    /// Captures an authorized or processing intent, moving it to `succeeded`.
    ///
    /// # Errors
    ///
    /// Returns a conflict unless the intent is in `requires_capture` or `processing`.
    pub async fn capture(
        &self,
        id: &str,
        request: payments::CapturePayment,
    ) -> Result<PaymentView, AppError> {
        request.validate()?;
        let mut row = self.load(id).await?;
        if request.payment_id != row.id {
            return Err(AppError::bad_request(
                "payment_id does not match the requested payment",
            ));
        }
        self.ensure_capture_allowed(&row.status)?;
        if row.connector_id.is_empty() {
            return Err(AppError::conflict("payment has no connector to capture"));
        }
        let workflow_name = format!("{}-capture", self.config.workflow_name);
        let execution_id = self
            .start_connector_execution(
                &workflow_name,
                &format!("{}.capture", row.connector_id),
                &request.payload_ciphertext,
                &request.payload_key_id,
                &row.result_key_id,
            )
            .await?;
        let now = self.now()?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                UPDATE_CAPTURE_SQL,
                [row.id.into(), execution_id.into(), now.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        row.status = STATUS_PROCESSING.to_owned();
        row.capture_execution_id = Some(execution_id);
        row.updated_at = now;
        Ok(row.into_view())
    }

    /// Voids an authorized payment through its connector.
    ///
    /// # Errors
    ///
    /// Returns a conflict unless the intent is in `requires_capture` or `processing`.
    pub async fn void(
        &self,
        id: &str,
        request: payments::VoidPayment,
    ) -> Result<PaymentView, AppError> {
        request.validate()?;
        let mut row = self.load(id).await?;
        if request.payment_id != row.id {
            return Err(AppError::bad_request(
                "payment_id does not match the requested payment",
            ));
        }
        self.ensure_capture_allowed(&row.status)?;
        if row.connector_id.is_empty() {
            return Err(AppError::conflict("payment has no connector to void"));
        }
        let workflow_name = format!("{}-void", self.config.workflow_name);
        let execution_id = self
            .start_connector_execution(
                &workflow_name,
                &format!("{}.void", row.connector_id),
                &request.payload_ciphertext,
                &request.payload_key_id,
                &row.result_key_id,
            )
            .await?;
        let now = self.now()?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                UPDATE_VOID_SQL,
                [row.id.into(), execution_id.into(), now.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        row.status = STATUS_PROCESSING.to_owned();
        row.void_execution_id = Some(execution_id);
        row.updated_at = now;
        Ok(row.into_view())
    }

    /// Lists the connector attempts recorded for one payment intent.
    ///
    /// The projection excludes ciphertext, key ids and provider payloads.
    ///
    /// # Errors
    ///
    /// Returns not-found when the intent does not exist and a storage error when the query fails.
    pub async fn attempts(&self, id: &str) -> Result<Vec<PaymentAttemptView>, AppError> {
        let payment = self.load(id).await?;
        let rows = self
            .database
            .connection()
            .query_all(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SELECT_ATTEMPTS_SQL,
                [payment.id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        rows.into_iter()
            .map(|row| {
                Ok(PaymentAttemptView {
                    id: row
                        .try_get::<Uuid>("", "id")
                        .map_err(|error| SeaErrorMap.map(error))?
                        .to_string(),
                    connector: row
                        .try_get("", "connector")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    attempt_index: row
                        .try_get("", "attempt_index")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    status: row
                        .try_get("", "status")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    provider_reference: row
                        .try_get("", "provider_reference")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    error_code: row
                        .try_get("", "error_code")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    latency_ms: row
                        .try_get("", "latency_ms")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    created_at: row
                        .try_get("", "created_at")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    updated_at: row
                        .try_get("", "updated_at")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    authorized_at: row
                        .try_get("", "authorized_at")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    captured_at: row
                        .try_get("", "captured_at")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    voided_at: row
                        .try_get("", "voided_at")
                        .map_err(|error| SeaErrorMap.map(error))?,
                })
            })
            .collect()
    }

    /// Starts a provider sync and returns the execution that will carry the sealed result.
    ///
    /// The local status does not move: the connector state is sealed to the requester, so the
    /// server cannot read it and must not guess.
    ///
    /// # Errors
    ///
    /// Returns a conflict when the intent is unconfirmed or has no connector.
    pub async fn sync(
        &self,
        id: &str,
        request: payments::SyncPayment,
    ) -> Result<PaymentView, AppError> {
        request.validate()?;
        let mut row = self.load(id).await?;
        if request.payment_id != row.id {
            return Err(AppError::bad_request(
                "payment_id does not match the requested payment",
            ));
        }
        if row.status == STATUS_REQUIRES_CONFIRMATION {
            return Err(AppError::conflict(
                "cannot sync a payment before confirmation",
            ));
        }
        if row.connector_id.is_empty() {
            return Err(AppError::conflict("payment has no connector to sync"));
        }
        let workflow_name = format!("{}-sync", self.config.workflow_name);
        let execution_id = self
            .start_connector_execution(
                &workflow_name,
                &format!("{}.sync", row.connector_id),
                &request.payload_ciphertext,
                &request.payload_key_id,
                &row.result_key_id,
            )
            .await?;
        let now = self.now()?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                UPDATE_SYNC_SQL,
                [row.id.into(), execution_id.into(), now.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        row.sync_execution_id = Some(execution_id);
        row.updated_at = now;
        Ok(row.into_view())
    }

    /// Records a refund against a succeeded payment.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the request fails validation, not-found when the
    /// payment is missing, and a conflict when the payment has not succeeded.
    pub async fn refund(
        &self,
        id: &str,
        request: payments::RefundPayment,
    ) -> Result<RefundView, AppError> {
        request.validate()?;
        let payment = self.load(id).await?;
        if request.payment_id != payment.id {
            return Err(AppError::bad_request(
                "payment_id does not match the requested payment",
            ));
        }
        if payment.status != STATUS_SUCCEEDED {
            return Err(AppError::conflict(format!(
                "cannot refund a payment in status {}",
                payment.status
            )));
        }
        if payment.connector_id.is_empty() {
            return Err(AppError::conflict("payment has no connector to refund"));
        }
        let workflow_name = format!("{}-refund", self.config.workflow_name);
        let execution_id = self
            .start_connector_execution(
                &workflow_name,
                &format!("{}.refund", payment.connector_id),
                &request.payload_ciphertext,
                &request.payload_key_id,
                &request.result_key_id,
            )
            .await?;
        let refund_id = Uuid::parse_str(&self.ids.next_id()).map_err(AppError::internal)?;
        let now = self.now()?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                INSERT_REFUND_WORKFLOW_SQL,
                [
                    refund_id.into(),
                    payment.merchant_id.into(),
                    payment.id.into(),
                    request.payload_ciphertext.as_str().into(),
                    request.result_key_id.as_str().into(),
                    payment.connector_id.as_str().into(),
                    execution_id.into(),
                    now.into(),
                ],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        Ok(RefundView {
            id: refund_id.to_string(),
            payment_id: payment.id.to_string(),
            status: STATUS_REFUND_PENDING.to_owned(),
            workflow_execution_id: Some(execution_id.to_string()),
            sync_execution_id: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Starts a provider sync for one refund and returns the execution carrying the sealed result.
    ///
    /// # Errors
    ///
    /// Returns not-found for an unknown refund, a bad request on a mismatched id, and a conflict
    /// when the refund has no connector.
    pub async fn sync_refund(
        &self,
        id: &str,
        request: payments::SyncRefund,
    ) -> Result<RefundView, AppError> {
        request.validate()?;
        let refund_id = Uuid::parse_str(id)
            .map_err(|error| AppError::bad_request(format!("invalid refund id: {error}")))?;
        if request.refund_id != refund_id {
            return Err(AppError::bad_request(
                "refund_id does not match the requested refund",
            ));
        }
        let row = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SELECT_REFUND_SYNC_SQL,
                [refund_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        let Some(row) = row else {
            return Err(AppError::not_found("refund not found"));
        };
        let connector_id: String = row
            .try_get("", "connector_id")
            .map_err(|error| SeaErrorMap.map(error))?;
        if connector_id.is_empty() {
            return Err(AppError::conflict("refund has no connector to sync"));
        }
        let result_key_id: String = row
            .try_get("", "result_key_id")
            .map_err(|error| SeaErrorMap.map(error))?;
        let workflow_name = format!("{}-refund-sync", self.config.workflow_name);
        let execution_id = self
            .start_connector_execution(
                &workflow_name,
                &format!("{connector_id}.sync"),
                &request.payload_ciphertext,
                &request.payload_key_id,
                &result_key_id,
            )
            .await?;
        let now = self.now()?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                UPDATE_REFUND_SYNC_SQL,
                [refund_id.into(), execution_id.into(), now.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        self.get_refund(id).await
    }

    /// Loads one refund by id.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a malformed id and not-found when no row matches.
    pub async fn get_refund(&self, id: &str) -> Result<RefundView, AppError> {
        let refund_id = Uuid::parse_str(id)
            .map_err(|error| AppError::bad_request(format!("invalid refund id: {error}")))?;
        let row = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SELECT_REFUND_SQL,
                [refund_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        let Some(row) = row else {
            return Err(AppError::not_found("refund not found"));
        };
        Ok(RefundView {
            id: row
                .try_get::<Uuid>("", "id")
                .map_err(|error| SeaErrorMap.map(error))?
                .to_string(),
            payment_id: row
                .try_get::<Uuid>("", "payment_intent_id")
                .map_err(|error| SeaErrorMap.map(error))?
                .to_string(),
            status: row
                .try_get("", "status")
                .map_err(|error| SeaErrorMap.map(error))?,
            workflow_execution_id: row
                .try_get::<Option<Uuid>>("", "workflow_execution_id")
                .map_err(|error| SeaErrorMap.map(error))?
                .map(|id| id.to_string()),
            sync_execution_id: row
                .try_get::<Option<Uuid>>("", "sync_execution_id")
                .map_err(|error| SeaErrorMap.map(error))?
                .map(|id| id.to_string()),
            created_at: row
                .try_get("", "created_at")
                .map_err(|error| SeaErrorMap.map(error))?,
            updated_at: row
                .try_get("", "updated_at")
                .map_err(|error| SeaErrorMap.map(error))?,
        })
    }

    async fn start_connector_execution(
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

    fn parse_id(&self, id: &str) -> Result<Uuid, AppError> {
        Uuid::parse_str(id)
            .map_err(|error| AppError::bad_request(format!("invalid payment id: {error}")))
    }

    /// Advances the payment or refund linked to a completed connector task.
    pub async fn record_task_result(&self, task_id: &str) -> Result<(), AppError> {
        let id =
            Uuid::parse_str(task_id).map_err(|error| AppError::bad_request(error.to_string()))?;
        let row = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SELECT_TASK_SQL,
                [id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        let Some(row) = row else {
            return Ok(());
        };
        let task_type: String = row
            .try_get("", "task_type")
            .map_err(|error| SeaErrorMap.map(error))?;
        let Some(execution_id) = row
            .try_get::<Option<Uuid>>("", "workflow_execution_id")
            .map_err(|error| SeaErrorMap.map(error))?
        else {
            return Ok(());
        };
        let transition = if task_type.ends_with(".authorize") {
            self.advance(UPDATE_AUTHORIZE_SQL, execution_id)
                .await?
                .map(|id| ("payment_intent.requires_capture", "payment_id", id))
        } else if task_type.ends_with(".capture") {
            self.advance(UPDATE_CAPTURE_SUCCESS_SQL, execution_id)
                .await?
                .map(|id| ("payment_intent.succeeded", "payment_id", id))
        } else if task_type.ends_with(".void") {
            self.advance(UPDATE_VOID_SUCCESS_SQL, execution_id)
                .await?
                .map(|id| ("payment_intent.canceled", "payment_id", id))
        } else if task_type.ends_with(".refund") {
            self.advance(UPDATE_REFUND_SUCCESS_SQL, execution_id)
                .await?
                .map(|id| ("refund.succeeded", "refund_id", id))
        } else if task_type.ends_with(".payout_cancel") {
            self.advance(UPDATE_PAYOUT_CANCEL_SQL, execution_id).await?;
            None
        } else if task_type.ends_with(".payout") {
            self.advance(UPDATE_PAYOUT_SQL, execution_id).await?;
            None
        } else {
            None
        };
        if let Some((topic, key, aggregate)) = transition {
            let status = topic.rsplit('.').next().unwrap_or_default();
            let payload = serde_json::json!({ key: aggregate.to_string(), "status": status });
            self.announce(topic, &aggregate.to_string(), payload)
                .await?;
            let attempt_status = match topic {
                "payment_intent.requires_capture" => Some("authorized"),
                "payment_intent.succeeded" => Some("captured"),
                "payment_intent.canceled" => Some("voided"),
                _ => None,
            };
            if let Some(attempt_status) = attempt_status {
                self.mark_attempt(aggregate, attempt_status).await?;
            }
        }
        Ok(())
    }

    async fn advance(&self, sql: &str, execution_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let row = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                sql,
                [execution_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        row.map(|row| row.try_get::<Uuid>("", "id"))
            .transpose()
            .map_err(|error| SeaErrorMap.map(error))
    }

    async fn record_attempt(&self, row: &PaymentRow) -> Result<(), AppError> {
        let attempt_id = Uuid::parse_str(&self.ids.next_id()).map_err(AppError::internal)?;
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                INSERT_ATTEMPT_SQL,
                [
                    attempt_id.into(),
                    row.attempt_count.into(),
                    row.updated_at.into(),
                    row.id.into(),
                ],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        Ok(())
    }

    async fn mark_attempt(&self, payment_id: Uuid, status: &str) -> Result<(), AppError> {
        self.database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                MARK_ATTEMPT_SQL,
                [payment_id.into(), status.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        Ok(())
    }

    async fn announce(
        &self,
        topic: &str,
        aggregate_id: &str,
        payload: serde_json::Value,
    ) -> Result<(), AppError> {
        let Some(outbox) = self.outbox.as_ref() else {
            return Ok(());
        };
        let event = OutboxEvent::new(
            self.ids.next_id(),
            topic,
            payload.to_string(),
            aggregate_id,
            self.now()?,
        );
        outbox.append(&event).await
    }

    async fn load(&self, id: &str) -> Result<PaymentRow, AppError> {
        let payment_id = self.parse_id(id)?;
        let row = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SELECT_PAYMENT_SQL,
                [payment_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        match row {
            Some(row) => self.payment_row(&row),
            None => Err(AppError::not_found("payment not found")),
        }
    }

    fn payment_row(&self, row: &QueryResult) -> Result<PaymentRow, AppError> {
        Ok(PaymentRow {
            id: row
                .try_get("", "id")
                .map_err(|error| SeaErrorMap.map(error))?,
            merchant_id: row
                .try_get("", "merchant_id")
                .map_err(|error| SeaErrorMap.map(error))?,
            status: row
                .try_get("", "status")
                .map_err(|error| SeaErrorMap.map(error))?,
            attempt_count: row
                .try_get("", "attempt_count")
                .map_err(|error| SeaErrorMap.map(error))?,
            result_key_id: row
                .try_get("", "result_key_id")
                .map_err(|error| SeaErrorMap.map(error))?,
            connector_id: row
                .try_get("", "connector_id")
                .map_err(|error| SeaErrorMap.map(error))?,
            capture_execution_id: row
                .try_get("", "capture_execution_id")
                .map_err(|error| SeaErrorMap.map(error))?,
            void_execution_id: row
                .try_get("", "void_execution_id")
                .map_err(|error| SeaErrorMap.map(error))?,
            sync_execution_id: row
                .try_get("", "sync_execution_id")
                .map_err(|error| SeaErrorMap.map(error))?,
            workflow_execution_id: row
                .try_get("", "workflow_execution_id")
                .map_err(|error| SeaErrorMap.map(error))?,
            created_at: row
                .try_get("", "created_at")
                .map_err(|error| SeaErrorMap.map(error))?,
            updated_at: row
                .try_get("", "updated_at")
                .map_err(|error| SeaErrorMap.map(error))?,
        })
    }

    fn ensure_status(&self, current: &str, allowed: &[&str], action: &str) -> Result<(), AppError> {
        if allowed.contains(&current) {
            return Ok(());
        }
        Err(AppError::conflict(format!(
            "cannot {action} a payment in status {current}"
        )))
    }

    fn ensure_confirm_allowed(&self, current: &str) -> Result<(), AppError> {
        self.ensure_status(current, &[STATUS_REQUIRES_CONFIRMATION], "confirm")
    }

    fn ensure_capture_allowed(&self, current: &str) -> Result<(), AppError> {
        self.ensure_status(
            current,
            &[STATUS_REQUIRES_CAPTURE, STATUS_PROCESSING],
            "capture",
        )
    }

    fn now(&self) -> Result<DateTime<Utc>, AppError> {
        DateTime::from_timestamp_millis(self.clock.now_millis())
            .ok_or_else(|| AppError::internal("clock out of range"))
    }

    fn hash(&self, value: &str) -> String {
        hex::encode(Sha256::digest(value.as_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use database::{Database, DatabaseBuilder};
    use errors::ErrorKind;
    use orchestrator::{ControlTokenVerifier, Engine, InMemoryTaskStore, InMemoryWorkflowStore};
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    use utils::{SystemClock, UuidV7};
    use uuid::Uuid;

    use super::{
        INSERT_ATTEMPT_SQL, INSERT_IDEMPOTENCY_SQL, INSERT_PAYMENT_SQL, MARK_ATTEMPT_SQL,
        SELECT_ATTEMPTS_SQL, SELECT_PAYMENT_SQL, STATUS_PROCESSING, STATUS_REQUIRES_CAPTURE,
        STATUS_REQUIRES_CONFIRMATION, UPDATE_CONFIRM_SQL,
    };
    use crate::PaymentApi;
    use crate::payment_api_config::PaymentApiConfig;

    fn engine() -> Arc<Engine> {
        let verifier = ControlTokenVerifier::new("payment-test-secret").expect("verifier");
        Arc::new(
            Engine::builder(
                Arc::new(InMemoryTaskStore::new()),
                Arc::new(InMemoryWorkflowStore::new()),
                verifier,
            )
            .build()
            .expect("engine"),
        )
    }

    fn api() -> PaymentApi {
        let database = DatabaseBuilder::new("postgres://user@localhost/omni")
            .build()
            .expect("lazy database");
        PaymentApi::new(
            database,
            engine(),
            Arc::new(UuidV7),
            Arc::new(SystemClock),
            PaymentApiConfig::default(),
        )
    }

    fn create_request(idempotency_key: &str) -> payments::CreatePayment {
        payments::CreatePayment {
            merchant_id: Uuid::now_v7(),
            idempotency_key: idempotency_key.to_owned(),
            payload_ciphertext: "sealed-payload".to_owned(),
            payload_key_id: "ck_1".to_owned(),
            result_key_id: "rk_1".to_owned(),
            connector_id: "stripe".to_owned(),
        }
    }

    #[tokio::test]
    async fn create_rejects_blank_ciphertext_before_touching_the_database() {
        let mut request = create_request("order_123");
        request.payload_ciphertext = String::new();
        let error = api().create(request).await.expect_err("invalid request");
        assert_eq!(error.kind(), ErrorKind::BadRequest);
    }

    #[tokio::test]
    async fn create_rejects_short_idempotency_key() {
        let error = api()
            .create(create_request("short"))
            .await
            .expect_err("invalid key");
        assert_eq!(error.kind(), ErrorKind::BadRequest);
    }

    #[tokio::test]
    async fn capture_guard_accepts_requires_capture_and_processing() {
        let api = api();
        assert!(api.ensure_capture_allowed(STATUS_REQUIRES_CAPTURE).is_ok());
        assert!(api.ensure_capture_allowed(STATUS_PROCESSING).is_ok());
    }

    #[tokio::test]
    async fn capture_guard_rejects_other_states() {
        let api = api();
        for status in [
            STATUS_REQUIRES_CONFIRMATION,
            "requires_payment_method",
            "succeeded",
            "canceled",
            "failed",
        ] {
            let error = api
                .ensure_capture_allowed(status)
                .expect_err("illegal capture");
            assert_eq!(error.kind(), ErrorKind::Conflict);
        }
    }

    #[tokio::test]
    async fn confirm_guard_only_accepts_requires_confirmation() {
        let api = api();
        assert!(
            api.ensure_confirm_allowed(STATUS_REQUIRES_CONFIRMATION)
                .is_ok()
        );
        assert!(api.ensure_confirm_allowed(STATUS_PROCESSING).is_err());
        assert!(api.ensure_confirm_allowed("succeeded").is_err());
    }

    #[test]
    fn insert_payment_sql_stores_sealed_payload_and_secret_hash() {
        assert!(INSERT_PAYMENT_SQL.contains("payload_ciphertext"));
        assert!(INSERT_PAYMENT_SQL.contains("payload_key_id"));
        assert!(INSERT_PAYMENT_SQL.contains("result_key_id"));
        assert!(INSERT_PAYMENT_SQL.contains("client_secret_hash"));
        assert!(!INSERT_PAYMENT_SQL.contains("requires_confirmation"));
        assert!(!INSERT_PAYMENT_SQL.contains("workflow_execution_id"));
    }

    #[test]
    fn attempt_projection_never_selects_ciphertext() {
        assert!(SELECT_ATTEMPTS_SQL.contains("provider_reference"));
        assert!(SELECT_ATTEMPTS_SQL.contains("ORDER BY attempt_index"));
        for forbidden in [
            "amount_ciphertext",
            "currency_ciphertext",
            "request_ciphertext",
            "response_ciphertext",
            "error_message_ciphertext",
        ] {
            assert!(
                !SELECT_ATTEMPTS_SQL.contains(forbidden),
                "projection leaks {forbidden}"
            );
        }
    }

    #[test]
    fn attempt_insert_copies_sealed_amounts_from_the_intent() {
        assert!(INSERT_ATTEMPT_SQL.contains("amount_ciphertext, currency_ciphertext"));
        assert!(INSERT_ATTEMPT_SQL.contains("FROM payment_intents"));
        assert!(!INSERT_ATTEMPT_SQL.contains("payload_ciphertext"));
    }

    #[test]
    fn attempt_marking_targets_the_latest_attempt() {
        assert!(MARK_ATTEMPT_SQL.contains("ORDER BY attempt_index DESC"));
        assert!(MARK_ATTEMPT_SQL.contains("captured_at"));
        assert!(MARK_ATTEMPT_SQL.contains("voided_at"));
    }

    #[test]
    fn select_payment_sql_never_returns_ciphertext() {
        assert!(SELECT_PAYMENT_SQL.contains("workflow_execution_id"));
        assert!(!SELECT_PAYMENT_SQL.contains("payload_ciphertext"));
        assert!(!SELECT_PAYMENT_SQL.contains("payload_key_id"));
        assert!(!SELECT_PAYMENT_SQL.contains("client_secret_hash"));
    }

    #[test]
    fn confirm_sql_advances_status_and_links_the_execution() {
        assert!(UPDATE_CONFIRM_SQL.contains("workflow_execution_id"));
        assert!(UPDATE_CONFIRM_SQL.contains("attempt_count = attempt_count + 1"));
        assert!(UPDATE_CONFIRM_SQL.contains("status = $2"));
    }

    #[test]
    fn idempotency_sql_opens_an_in_progress_record() {
        assert!(INSERT_IDEMPOTENCY_SQL.contains("'in_progress'"));
        assert!(INSERT_IDEMPOTENCY_SQL.contains("expires_at"));
        assert!(!INSERT_IDEMPOTENCY_SQL.contains("response_ciphertext"));
    }

    fn ignored_database() -> Database {
        let url = std::env::var("APP_DATABASE_URL")
            .expect("APP_DATABASE_URL must be set for ignored tests");
        DatabaseBuilder::new(url).build().expect("database")
    }

    fn ignored_api(database: Database) -> PaymentApi {
        PaymentApi::new(
            database,
            engine(),
            Arc::new(UuidV7),
            Arc::new(SystemClock),
            PaymentApiConfig::default(),
        )
    }

    async fn seed_merchant(database: &Database) -> Uuid {
        let merchant_id = Uuid::now_v7();
        database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "INSERT INTO merchants (id, merchant_code, display_name) VALUES ($1, $2, $3)",
                [
                    merchant_id.into(),
                    format!("merchant_{merchant_id}").into(),
                    "Payment API test merchant".into(),
                ],
            ))
            .await
            .expect("insert merchant");
        merchant_id
    }

    #[tokio::test]
    #[ignore = "requires APP_DATABASE_URL and a live PostgreSQL database"]
    async fn creates_and_reads_a_payment_against_postgres() {
        let database = ignored_database();
        database.connect().await.expect("connect");
        database.migrate().await.expect("migrate");
        let merchant_id = seed_merchant(&database).await;
        let api = ignored_api(database);
        let mut request = create_request("order_123");
        request.merchant_id = merchant_id;

        let created = api.create(request).await.expect("create");
        assert_eq!(created.status, STATUS_REQUIRES_CONFIRMATION);
        assert_eq!(created.merchant_id, merchant_id.to_string());

        let loaded = api.get(&created.id).await.expect("get");
        assert_eq!(loaded, created);
    }

    #[tokio::test]
    #[ignore = "requires APP_DATABASE_URL and a live PostgreSQL database"]
    async fn duplicate_idempotency_key_conflicts_against_postgres() {
        let database = ignored_database();
        database.connect().await.expect("connect");
        database.migrate().await.expect("migrate");
        let merchant_id = seed_merchant(&database).await;
        let api = ignored_api(database);
        let mut request = create_request("order_456");
        request.merchant_id = merchant_id;
        api.create(request.clone()).await.expect("first create");

        let error = api.create(request).await.expect_err("replay");
        assert_eq!(error.kind(), ErrorKind::Conflict);
    }
    #[test]
    fn connector_results_advance_payments_and_refunds() {
        assert!(super::UPDATE_AUTHORIZE_SQL.contains("requires_capture"));
        assert!(super::UPDATE_AUTHORIZE_SQL.contains("workflow_execution_id"));
        assert!(super::UPDATE_CAPTURE_SUCCESS_SQL.contains("capture_execution_id"));
        assert!(super::UPDATE_CAPTURE_SUCCESS_SQL.contains("status = 'succeeded'"));
        assert!(super::UPDATE_REFUND_SUCCESS_SQL.contains("workflow_execution_id"));
        assert!(super::UPDATE_REFUND_SUCCESS_SQL.contains("succeeded_at"));
    }
}
