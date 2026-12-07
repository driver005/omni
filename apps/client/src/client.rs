//! Demo client: publishes prekeys, seals a task, starts a workflow, and decrypts the result.

use std::time::Duration;

use contracts::{StartWorkflow, TaskView};
use errors::{AppError, ErrorKind};

use crate::client_config::ClientConfig;
use crate::client_identity::ClientIdentity;
use crate::execution_view::ExecutionView;
use crate::final_result::FinalResult;
use crate::health_response::HealthResponse;
use crate::http_transport::HttpTransport;
use crate::result_decryptor::ResultDecryptor;
use crate::start_workflow_response::StartWorkflowResponse;
use crate::task_encryptor::TaskEncryptor;
use crate::workflow_spec::WorkflowSpec;

const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// Client wired to one control-plane configuration.
#[derive(Debug, Clone)]
pub struct Client {
    config: ClientConfig,
    transport: HttpTransport,
}

impl Client {
    /// Builds a client from configuration.
    #[must_use]
    pub fn new(config: ClientConfig) -> Self {
        let transport = HttpTransport::new(&config);
        Self { config, transport }
    }

    /// Publishes prekeys, registers and starts an encrypted workflow, then polls for
    /// completion and decrypts the worker's sealed result.
    pub async fn run(&self) -> Result<(), AppError> {
        self.check_health().await?;
        let identity = ClientIdentity::generate(self.config.client_key_id())?;
        identity.publish(&self.transport).await?;
        println!(
            "{}",
            serde_json::json!({"state": "KEYS_PUBLISHED", "key_id": identity.key_id()})
        );

        self.register_workflow().await?;
        let sealed = TaskEncryptor
            .seal(
                &self.transport,
                &identity,
                self.config.worker_key_id(),
                self.config.marker(),
            )
            .await?;
        println!(
            "{}",
            serde_json::json!({"state": "TASK_SEALED", "worker_key_id": self.config.worker_key_id()})
        );
        let execution_id = self.start_workflow(&sealed).await?;
        self.wait_for_completion(&execution_id).await?;
        self.verify_result(&identity, &execution_id).await
    }

    /// Configuration backing this client.
    #[must_use]
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    async fn check_health(&self) -> Result<(), AppError> {
        let health: HealthResponse = self.transport.get_json("/health").await?;
        if health.status() != "ok" {
            return Err(AppError::request(
                ErrorKind::Unavailable,
                format!("engine health is {}", health.status()),
            ));
        }
        println!(
            "{}",
            serde_json::json!({"state": "HEALTHY", "status": "ok"})
        );
        Ok(())
    }

    async fn register_workflow(&self) -> Result<(), AppError> {
        let definition = self.workflow_spec().definition();
        let _: serde_json::Value = self
            .transport
            .post_json("/v1/workflows", &definition)
            .await?;
        println!(
            "{}",
            serde_json::json!({
                "state": "WORKFLOW_REGISTERED",
                "name": definition.name,
                "version": definition.version,
            })
        );
        Ok(())
    }

    async fn start_workflow(&self, sealed_input: &str) -> Result<String, AppError> {
        let start = StartWorkflow {
            name: self.config.workflow_name().to_owned(),
            version: 1,
            input_ciphertext: sealed_input.to_owned(),
            input_key_id: self.config.worker_key_id().to_owned(),
            recipient_key_id: self.config.worker_key_id().to_owned(),
        };
        let response: StartWorkflowResponse = self
            .transport
            .post_json("/v1/workflows/start", &start)
            .await?;
        let execution_id = response.execution_id().to_owned();
        println!(
            "{}",
            serde_json::json!({"state": "EXECUTION_STARTED", "execution_id": execution_id})
        );
        Ok(execution_id)
    }

    async fn wait_for_completion(&self, execution_id: &str) -> Result<(), AppError> {
        let path = format!("/v1/executions/{execution_id}");
        let deadline =
            tokio::time::Instant::now() + Duration::from_secs(self.config.timeout_secs());
        let mut previous = String::new();
        loop {
            let view: ExecutionView = self.transport.get_json(&path).await?;
            let status = view.status();
            if status != previous {
                println!(
                    "{}",
                    serde_json::json!({
                        "state": "EXECUTION_STATUS",
                        "execution_id": execution_id,
                        "status": status,
                    })
                );
                previous = status.to_owned();
            }
            match status {
                "COMPLETED" => return Ok(()),
                "FAILED" | "CANCELLED" => {
                    return Err(AppError::internal(format!(
                        "execution {execution_id} ended {status}"
                    )));
                }
                _ => {}
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(AppError::request(
                    ErrorKind::Unavailable,
                    format!(
                        "execution {execution_id} did not finish within {}s",
                        self.config.timeout_secs()
                    ),
                ));
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    async fn verify_result(
        &self,
        identity: &ClientIdentity,
        execution_id: &str,
    ) -> Result<(), AppError> {
        let path = format!("/v1/tasks?workflow_id={execution_id}");
        let tasks: Vec<TaskView> = self.transport.get_json(&path).await?;
        let sealed = tasks
            .iter()
            .rev()
            .find(|task| {
                task.output_ciphertext.is_some()
                    && task.output_key_id.as_deref() == Some(self.config.client_key_id())
            })
            .and_then(|task| task.output_ciphertext.clone())
            .ok_or_else(|| AppError::not_found("no result sealed to this client"))?;
        let plaintext = ResultDecryptor.open(identity, &sealed)?;
        if plaintext != self.config.marker() {
            return Err(AppError::Crypto(
                "decrypted result does not match the sealed input".to_owned(),
            ));
        }
        let line = serde_json::to_string(&FinalResult::completed(execution_id))
            .map_err(AppError::internal)?;
        println!("{line}");
        println!(
            "{}",
            serde_json::json!({"state": "DECRYPTED", "bytes": plaintext.len(), "matches": true})
        );
        Ok(())
    }

    fn workflow_spec(&self) -> WorkflowSpec {
        WorkflowSpec::builder()
            .workflow_name(self.config.workflow_name())
            .client_key_id(self.config.client_key_id())
            .worker_key_id(self.config.worker_key_id())
            .task_type(self.config.task_type())
            .build()
    }
}
