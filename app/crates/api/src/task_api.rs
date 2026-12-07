use std::sync::Arc;

use contracts::{ClaimRequest, ClaimResponse, ResultRequest, TaskView};
use database::TaskStore;
use errors::AppError;

use crate::api_config::ApiConfig;
use webhooks::WebhookSigner;

/// Task scheduling surface used by both generated routes and the worker.
pub struct TaskApi {
    tasks: Arc<dyn TaskStore>,
    signer: Arc<WebhookSigner>,
    config: ApiConfig,
}

impl TaskApi {
    /// Builds the surface over a task store and result verifier.
    #[must_use]
    pub fn new(tasks: Arc<dyn TaskStore>, signer: Arc<WebhookSigner>, config: ApiConfig) -> Self {
        Self {
            tasks,
            signer,
            config,
        }
    }

    /// Leases claimable tasks to a worker.
    pub async fn claim(&self, request: ClaimRequest) -> Result<ClaimResponse, AppError> {
        if request.worker_id.trim().is_empty() {
            return Err(AppError::bad_request("worker_id is required"));
        }
        if request.task_types.is_empty() {
            return Err(AppError::bad_request("task_types must not be empty"));
        }
        let lease = request
            .lease_seconds
            .clamp(1, self.config.max_lease_seconds);
        let limit = request.limit.clamp(1, 100);
        let tasks = self
            .tasks
            .claim(&request.worker_id, &request.task_types, lease, limit)
            .await?;
        Ok(ClaimResponse { tasks })
    }

    /// Validates a worker result and verifies its signature without recording it.
    ///
    /// The orchestrator records the terminal result so the DAG advances exactly once.
    pub fn verify_result(&self, request: &ResultRequest) -> Result<(), AppError> {
        if request.success {
            self.validate_ciphertext(&request.output_ciphertext)?;
        } else if request.output_ciphertext.len() > self.config.max_ciphertext_bytes {
            return Err(AppError::bad_request("output_ciphertext exceeds limit"));
        }
        if let Some(token) = request.control_token.as_ref() {
            token.validate_shape()?;
        }
        self.signer.verify(request)
    }

    /// Records a worker result after verifying its signature.
    pub async fn complete(
        &self,
        task_id: &str,
        worker_id: &str,
        request: ResultRequest,
    ) -> Result<(), AppError> {
        self.verify_result(&request)?;
        self.tasks
            .complete(
                task_id,
                worker_id,
                &request.output_ciphertext,
                &request.output_key_id,
                request.control_token.as_ref(),
            )
            .await
    }

    /// Marks a task failed with a machine-readable code.
    pub async fn fail(&self, task_id: &str, error_code: &str) -> Result<(), AppError> {
        if error_code.is_empty() || error_code.len() > 64 {
            return Err(AppError::bad_request("error_code is invalid"));
        }
        self.tasks.fail(task_id, error_code).await
    }

    /// Extends a lease.
    pub async fn renew(
        &self,
        task_id: &str,
        worker_id: &str,
        lease_seconds: i64,
    ) -> Result<bool, AppError> {
        let lease = lease_seconds.clamp(1, self.config.max_lease_seconds);
        self.tasks.renew(task_id, worker_id, lease).await
    }

    /// Lists tasks for a workflow.
    pub async fn list(&self, workflow_id: &str) -> Result<Vec<TaskView>, AppError> {
        self.tasks.by_workflow(workflow_id).await
    }

    /// Inserts an already validated task row.
    pub async fn insert(&self, task: &entities::TaskInstance) -> Result<(), AppError> {
        self.tasks.insert_task(task).await
    }

    fn validate_ciphertext(&self, ciphertext: &str) -> Result<(), AppError> {
        if ciphertext.is_empty() {
            return Err(AppError::bad_request("output_ciphertext is required"));
        }
        if ciphertext.len() > self.config.max_ciphertext_bytes {
            return Err(AppError::bad_request("output_ciphertext exceeds limit"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::TaskApi;
    use crate::api_config::ApiConfig;
    use contracts::{ClaimRequest, ResultRequest};
    use std::sync::Arc;
    use webhooks::WebhookSigner;

    struct EmptyTasks;

    #[async_trait::async_trait]
    impl database::TaskStore for EmptyTasks {
        async fn insert_task(
            &self,
            _task: &entities::TaskInstance,
        ) -> Result<(), errors::AppError> {
            Ok(())
        }

        async fn claim(
            &self,
            _worker_id: &str,
            _task_types: &[String],
            _lease_seconds: i64,
            _limit: i64,
        ) -> Result<Vec<contracts::TaskView>, errors::AppError> {
            Ok(Vec::new())
        }

        async fn complete(
            &self,
            _task_id: &str,
            _worker_id: &str,
            _output_ciphertext: &str,
            _output_key_id: &str,
            _control_token: Option<&contracts::ControlToken>,
        ) -> Result<(), errors::AppError> {
            Ok(())
        }

        async fn fail(&self, _task_id: &str, _error_code: &str) -> Result<(), errors::AppError> {
            Ok(())
        }

        async fn renew(
            &self,
            _task_id: &str,
            _worker_id: &str,
            _lease_seconds: i64,
        ) -> Result<bool, errors::AppError> {
            Ok(false)
        }

        async fn requeue_expired(&self) -> Result<u64, errors::AppError> {
            Ok(0)
        }

        async fn by_workflow(
            &self,
            _workflow_id: &str,
        ) -> Result<Vec<contracts::TaskView>, errors::AppError> {
            Ok(Vec::new())
        }
    }

    fn signer() -> Arc<WebhookSigner> {
        Arc::new(WebhookSigner::new(b"0123456789abcdef0123456789abcdef").expect("secret"))
    }

    fn api() -> TaskApi {
        TaskApi::new(Arc::new(EmptyTasks), signer(), ApiConfig::default())
    }

    #[test]
    fn failure_result_may_carry_an_empty_output() {
        let result = ResultRequest {
            task_id: "task-1".to_owned(),
            success: false,
            output_ciphertext: String::new(),
            output_key_id: "key-1".to_owned(),
            control_token: None,
            signature: String::new(),
        };
        let mut signed = result;
        signer().sign(&mut signed).expect("sign");
        assert!(api().verify_result(&signed).is_ok());
    }

    #[test]
    fn success_result_still_requires_an_output() {
        let mut result = ResultRequest {
            task_id: "task-1".to_owned(),
            success: true,
            output_ciphertext: String::new(),
            output_key_id: "key-1".to_owned(),
            control_token: None,
            signature: String::new(),
        };
        signer().sign(&mut result).expect("sign");
        let error = api().verify_result(&result).expect_err("missing output");
        assert!(error.to_string().contains("output_ciphertext is required"));
    }

    #[tokio::test]
    async fn rejects_empty_worker_id() {
        let request = ClaimRequest {
            worker_id: String::new(),
            task_types: vec!["x".to_owned()],
            lease_seconds: 30,
            limit: 1,
        };
        assert!(api().claim(request).await.is_err());
    }

    #[tokio::test]
    async fn rejects_unsigned_result() {
        let request = ResultRequest {
            task_id: "t1".to_owned(),
            success: true,
            output_ciphertext: "sealed".to_owned(),
            output_key_id: "k1".to_owned(),
            control_token: None,
            signature: "00".to_owned(),
        };
        assert!(api().complete("t1", "w1", request).await.is_err());
    }

    #[tokio::test]
    async fn accepts_a_correctly_signed_result() {
        let mut request = ResultRequest {
            task_id: "t1".to_owned(),
            success: true,
            output_ciphertext: "sealed".to_owned(),
            output_key_id: "k1".to_owned(),
            control_token: None,
            signature: String::new(),
        };
        signer().sign(&mut request).expect("sign");
        assert!(api().complete("t1", "w1", request).await.is_ok());
    }
}
