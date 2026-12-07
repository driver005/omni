use std::sync::Arc;
use std::time::Duration;

use contracts::{ClaimRequest, ClaimResponse, ResultRequest, TaskView};
use settings::{Settings, SettingsLoader};
use webhooks::WebhookSigner;

use crate::result_encryptor::ResultEncryptor;
use crate::session_responder::SessionResponder;
use crate::worker_identity::WorkerIdentity;

/// Worker process: owns the application database pool and executes encrypted tasks.
#[derive(Debug, Default, Clone, Copy)]
pub struct Worker;

impl Worker {
    /// Runs the claim/execute/result loop until shutdown.
    pub async fn run(&self) -> i32 {
        logging::Logging.init("info");
        match self.loop_until_shutdown().await {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("worker failed: {error}");
                1
            }
        }
    }

    async fn loop_until_shutdown(&self) -> Result<(), errors::AppError> {
        let settings = SettingsLoader::new().load()?;
        let secret = if settings.worker.webhook_secret.is_empty() {
            b"dev-only-secret-not-for-production".to_vec()
        } else {
            settings.worker.webhook_secret.clone().into_bytes()
        };
        let signer = std::sync::Arc::new(WebhookSigner::new(&secret)?);
        if !settings.worker.database_url.is_empty() {
            let pool = sqlx::PgPool::connect(&settings.worker.database_url)
                .await
                .map_err(|error| errors::AppError::Storage(error.to_string()))?;
            pool.acquire()
                .await
                .map_err(|error| errors::AppError::Storage(error.to_string()))?;
            tracing::info!("worker application database pool ready");
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(errors::AppError::internal)?;
        let identity = Arc::new(WorkerIdentity::generate(settings.worker.id.clone())?);
        identity
            .publish(
                &client,
                &settings.worker.engine_url,
                &settings.auth.api_token,
            )
            .await?;
        let responder = SessionResponder::new();
        let encryptor = ResultEncryptor::new(
            Arc::clone(&identity),
            settings.worker.engine_url.as_str(),
            settings.auth.api_token.as_str(),
        );

        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {
                    tracing::info!("worker shutdown requested");
                    return Ok(());
                }
                _ = tokio::time::sleep(Duration::from_millis(settings.worker.poll_interval_ms)) => {}
            }
            self.tick(
                &client, &signer, &settings, &identity, &responder, &encryptor,
            )
            .await?;
        }
    }

    async fn tick(
        &self,
        client: &reqwest::Client,
        signer: &WebhookSigner,
        settings: &Settings,
        identity: &WorkerIdentity,
        responder: &SessionResponder,
        encryptor: &ResultEncryptor,
    ) -> Result<(), errors::AppError> {
        let engine = settings.worker.engine_url.trim_end_matches('/');
        let mut request = client
            .post(format!("{engine}/v1/tasks/claim"))
            .json(&ClaimRequest {
                worker_id: settings.worker.id.clone(),
                task_types: settings.worker.task_types.clone(),
                lease_seconds: 30,
                limit: 1,
            });
        if !settings.auth.api_token.is_empty() {
            request = request.bearer_auth(&settings.auth.api_token);
        }
        let response = request.send().await.map_err(|error| {
            errors::AppError::request(errors::ErrorKind::Unavailable, error.to_string())
        })?;
        if !response.status().is_success() {
            return Err(errors::AppError::request(
                errors::ErrorKind::Unavailable,
                format!("claim returned {}", response.status()),
            ));
        }
        let claimed: ClaimResponse = response.json().await.map_err(errors::AppError::internal)?;
        for task in claimed.tasks {
            tracing::info!(task_id = %task.id, "claimed opaque task");
            tracing::debug!(task_id = %task.id, "executing task");
            let mut result = match self
                .execute(identity, responder, encryptor, client, &task)
                .await
            {
                Ok(output_ciphertext) => ResultRequest {
                    task_id: task.id.clone(),
                    success: true,
                    output_ciphertext,
                    output_key_id: task.result_key_id.clone(),
                    control_token: None,
                    signature: String::new(),
                },
                Err(error) => {
                    tracing::warn!(task_id = %task.id, error = %error, "task execution failed");
                    ResultRequest {
                        task_id: task.id.clone(),
                        success: false,
                        output_ciphertext: String::new(),
                        output_key_id: task.result_key_id.clone(),
                        control_token: None,
                        signature: String::new(),
                    }
                }
            };
            tracing::debug!(task_id = %task.id, success = result.success, "posting result");
            signer.sign(&mut result)?;
            let response = client
                .post(format!("{engine}/v1/tasks/{}/result", task.id))
                .header("x-worker-id", &settings.worker.id)
                .json(&result)
                .send()
                .await
                .map_err(|error| {
                    errors::AppError::request(errors::ErrorKind::Unavailable, error.to_string())
                })?;
            if !response.status().is_success() {
                let status = response.status();
                let body = response.text().await.unwrap_or_default();
                tracing::warn!(task_id = %task.id, %status, body = %body, "result rejected");
            }
        }
        Ok(())
    }

    async fn execute(
        &self,
        identity: &WorkerIdentity,
        responder: &SessionResponder,
        encryptor: &ResultEncryptor,
        client: &reqwest::Client,
        task: &TaskView,
    ) -> Result<String, errors::AppError> {
        if task.result_key_id.trim().is_empty() {
            return Err(errors::AppError::bad_request("task has no result key id"));
        }
        let (_session_id, plaintext, _session) =
            responder.open(identity, &task.input_ciphertext)?;
        // Echo task: the decrypted payload is the result, sealed to the requester.
        encryptor
            .seal(client, &task.result_key_id, &plaintext)
            .await
    }
}
