use std::sync::Arc;

use bytes::Bytes;
use chrono::Utc;
use contracts::{
    ClaimRequest, CreateTask, PreKeyBundle, ResultRequest, StartWorkflow, WorkflowDefinition,
};
use errors::AppError;
use orchestrator::TaskOutcome;
use routing::{Handler, RequestContext};
use serde_json::json;
use uuid::Uuid;

use crate::json_body::JsonBody;
use crate::json_response::JsonResponse;
use crate::query_params::QueryParams;
use crate::renew_task::RenewTask;
use crate::{ApiOperation, ApiState, EnqueueMessage, PullMessages};

/// One request handler for every generated operation.
pub struct ApiHandler {
    operation: ApiOperation,
    state: Arc<ApiState>,
}

impl ApiHandler {
    /// Binds an operation to shared state.
    #[must_use]
    pub fn new(operation: ApiOperation, state: Arc<ApiState>) -> Self {
        Self { operation, state }
    }

    fn path_param(&self, request: &http::Request<Bytes>, name: &str) -> Result<String, AppError> {
        request
            .extensions()
            .get::<RequestContext>()
            .and_then(|context| context.param(name))
            .map(str::to_owned)
            .ok_or_else(|| AppError::bad_request(format!("missing path parameter {name}")))
    }

    fn worker_id(&self, request: &http::Request<Bytes>) -> Result<String, AppError> {
        request
            .headers()
            .get("x-worker-id")
            .and_then(|value| value.to_str().ok())
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| AppError::unauthorized("missing x-worker-id"))
    }

    async fn route(
        &self,
        request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError> {
        let response = JsonResponse;
        let body = JsonBody;
        match self.operation {
            ApiOperation::Health => response.ok(&json!({"status": "ok"})),
            ApiOperation::TaskList => {
                let workflow_id = QueryParams
                    .get(&request, "workflow_id")
                    .ok_or_else(|| AppError::bad_request("workflow_id is required"))?;
                let tasks = self.state.tasks().list(&workflow_id).await?;
                response.ok(&tasks)
            }
            ApiOperation::TaskCreate => {
                let input: CreateTask = body.parse(&request)?;
                let now = Utc::now();
                let task = entities::TaskInstance {
                    id: Uuid::parse_str(&self.state.ids().next_id()).map_err(AppError::internal)?,
                    workflow_id: Uuid::parse_str(&input.workflow_id)
                        .map_err(|error| AppError::bad_request(error.to_string()))?,
                    workflow_execution_id: Uuid::parse_str(&input.workflow_execution_id)
                        .map_err(|error| AppError::bad_request(error.to_string()))?,
                    node_id: input.node_id,
                    task_type: input.task_type,
                    status: "PENDING".to_owned(),
                    attempt: 0,
                    max_attempts: i32::try_from(input.max_attempts.max(1)).unwrap_or(3),
                    input_ciphertext: input.input_ciphertext,
                    input_key_id: input.input_key_id,
                    result_key_id: input.result_key_id,
                    output_ciphertext: None,
                    output_key_id: None,
                    control_token: None,
                    branch_index: None,
                    join_node_id: None,
                    iteration: 0,
                    lease_until: None,
                    worker_id: None,
                    error_code: None,
                    available_at: None,
                    created_at: now,
                    updated_at: now,
                };
                self.state.tasks().insert(&task).await?;
                response.created(&json!({"id": task.id.to_string()}))
            }
            ApiOperation::TaskClaim => {
                let input: ClaimRequest = body.parse(&request)?;
                let claimed = self.state.tasks().claim(input).await?;
                response.ok(&claimed)
            }
            ApiOperation::TaskResult => {
                let task_id = self.path_param(&request, "id")?;
                let worker_id = self.worker_id(&request)?;
                let input: ResultRequest = body.parse(&request)?;
                let outcome = {
                    let mut outcome = TaskOutcome::new(input.success, &input.output_ciphertext)
                        .with_output_key(&input.output_key_id);
                    if let Some(token) = input.control_token.clone() {
                        outcome = outcome.with_control_token(token);
                    }
                    outcome
                };
                let _ = worker_id;
                self.state.tasks().verify_result(&input)?;
                self.state
                    .engine()
                    .on_task_terminal(&task_id, &outcome)
                    .await?;
                if input.success {
                    self.state.payments().record_task_result(&task_id).await?;
                }
                response.ok(&json!({"ok": true}))
            }
            ApiOperation::TaskRenew => {
                let task_id = self.path_param(&request, "id")?;
                let input: RenewTask = body.parse(&request)?;
                let renewed = self
                    .state
                    .tasks()
                    .renew(&task_id, &input.worker_id, input.lease_seconds)
                    .await?;
                response.ok(&json!({"renewed": renewed}))
            }
            ApiOperation::MessageEnqueue => {
                let input: EnqueueMessage = body.parse(&request)?;
                let envelope = self.state.messages().enqueue(input).await?;
                response.created(&json!({"message_id": envelope.message_id}))
            }
            ApiOperation::MessagePull => {
                let input: PullMessages = body.parse(&request)?;
                let messages = self.state.messages().pull(input).await?;
                response.ok(&messages)
            }
            ApiOperation::MessageAck => {
                let id = self.path_param(&request, "id")?;
                self.state.messages().ack(&id).await?;
                response.no_content()
            }
            ApiOperation::MessageNack => {
                let id = self.path_param(&request, "id")?;
                self.state.messages().nack(&id).await?;
                response.no_content()
            }
            ApiOperation::KeyPut => {
                let key_id = self.path_param(&request, "id")?;
                let mut bundle: PreKeyBundle = body.parse(&request)?;
                if bundle.key_id.is_empty() {
                    bundle.key_id = key_id;
                }
                self.state.keys().put(bundle).await?;
                response.no_content()
            }
            ApiOperation::KeyGet => {
                let key_id = self.path_param(&request, "id")?;
                let bundle = self.state.keys().get(&key_id).await?;
                response.ok(&bundle)
            }
            ApiOperation::WorkflowUpsert => {
                let definition: WorkflowDefinition = body.parse(&request)?;
                let id = self.state.workflows().upsert(definition).await?;
                response.created(&json!({"id": id}))
            }
            ApiOperation::WorkflowGet => {
                let name = self.path_param(&request, "name")?;
                let version = self.path_param(&request, "version")?;
                let version: u32 = version
                    .parse()
                    .map_err(|_| AppError::bad_request("version must be a number"))?;
                let definition = self.state.workflows().get(&name, version).await?;
                response.ok(&definition)
            }
            ApiOperation::WorkflowStart => {
                let input: StartWorkflow = body.parse(&request)?;
                let execution_id = self.state.engine().start_workflow(&input).await?;
                response.created(&json!({"execution_id": execution_id}))
            }
            ApiOperation::ExecutionGet => {
                let id = self.path_param(&request, "id")?;
                let record = self.state.engine().execution(&id).await?;
                match record {
                    Some(record) => response.ok(&json!({
                        "id": record.id(),
                        "name": record.name(),
                        "version": record.version(),
                        "status": record.status().as_str(),
                        "child_execution_id": record.child_execution_id(),
                        "created_at": record.created_at(),
                        "updated_at": record.updated_at(),
                    })),
                    None => Err(AppError::not_found("execution not found")),
                }
            }
            ApiOperation::PaymentCreate => {
                let input: payments::CreatePayment = body.parse(&request)?;
                let view = self.state.payments().create(input).await?;
                response.created(&view)
            }
            ApiOperation::PaymentGet => {
                let id = self.path_param(&request, "id")?;
                let view = self.state.payments().get(&id).await?;
                response.ok(&view)
            }
            ApiOperation::PayoutCreate => {
                let input: payments::CreatePayout = body.parse(&request)?;
                let view = self.state.payouts().create(input).await?;
                response.created(&view)
            }
            ApiOperation::PayoutGet => {
                let id = self.path_param(&request, "id")?;
                let view = self.state.payouts().get(&id).await?;
                response.ok(&view)
            }
            ApiOperation::PayoutCancel => {
                let id = self.path_param(&request, "id")?;
                let input: payments::CancelPayout = body.parse(&request)?;
                let view = self.state.payouts().cancel(&id, input).await?;
                response.ok(&view)
            }
            ApiOperation::MandateGet => {
                let id = self.path_param(&request, "id")?;
                let view = self.state.mandates().get(&id).await?;
                response.ok(&view)
            }
            ApiOperation::MandateRevoke => {
                let id = self.path_param(&request, "id")?;
                let view = self.state.mandates().revoke(&id).await?;
                response.ok(&view)
            }
            ApiOperation::WebhookEndpointCreate => {
                let input: crate::CreateWebhookEndpoint = body.parse(&request)?;
                let view = self.state.webhook_endpoints().create(input).await?;
                response.created(&view)
            }
            ApiOperation::WebhookEndpointList => {
                let merchant = QueryParams.get(&request, "merchant_id");
                let views = self
                    .state
                    .webhook_endpoints()
                    .list(merchant.as_deref())
                    .await?;
                response.ok(&views)
            }
            ApiOperation::WebhookEndpointDelete => {
                let id = self.path_param(&request, "id")?;
                self.state.webhook_endpoints().delete(&id).await?;
                response.no_content()
            }
            ApiOperation::PaymentAttempts => {
                let id = self.path_param(&request, "id")?;
                let attempts = self.state.payments().attempts(&id).await?;
                response.ok(&attempts)
            }
            ApiOperation::PaymentConfirm => {
                let id = self.path_param(&request, "id")?;
                let input: payments::ConfirmPayment = body.parse(&request)?;
                let view = self.state.payments().confirm(&id, input).await?;
                response.ok(&view)
            }
            ApiOperation::PaymentCapture => {
                let id = self.path_param(&request, "id")?;
                let input: payments::CapturePayment = body.parse(&request)?;
                let view = self.state.payments().capture(&id, input).await?;
                response.ok(&view)
            }
            ApiOperation::PaymentRefund => {
                let id = self.path_param(&request, "id")?;
                let input: payments::RefundPayment = body.parse(&request)?;
                let view = self.state.payments().refund(&id, input).await?;
                response.created(&view)
            }
            ApiOperation::PaymentVoid => {
                let id = self.path_param(&request, "id")?;
                let input: payments::VoidPayment = body.parse(&request)?;
                let view = self.state.payments().void(&id, input).await?;
                response.ok(&view)
            }
            ApiOperation::PaymentSync => {
                let id = self.path_param(&request, "id")?;
                let input: payments::SyncPayment = body.parse(&request)?;
                let view = self.state.payments().sync(&id, input).await?;
                response.ok(&view)
            }
            ApiOperation::RefundSync => {
                let id = self.path_param(&request, "id")?;
                let input: payments::SyncRefund = body.parse(&request)?;
                let view = self.state.payments().sync_refund(&id, input).await?;
                response.ok(&view)
            }
            ApiOperation::RefundGet => {
                let id = self.path_param(&request, "id")?;
                let view = self.state.payments().get_refund(&id).await?;
                response.ok(&view)
            }
            ApiOperation::GenericCrud => {
                Err(AppError::internal("generic CRUD routes use CrudHandler"))
            }
        }
    }
}

#[async_trait::async_trait]
impl Handler for ApiHandler {
    async fn handle(
        &self,
        request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError> {
        self.state
            .authorizer()
            .authorize(self.operation, &request)?;
        self.route(request).await
    }
}
