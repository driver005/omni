use std::marker::PhantomData;
use std::time::Duration;

use contracts::{ClaimRequest, ClaimResponse, ConnectorEnvelope, ResultRequest, TaskView};

use crate::core::{ConnectorError, ConnectorRequest};
use crate::operation::Operation;
use crate::provider::Provider;
use crate::runtime::config::ConnectorConfig;
use crate::runtime::context::WorkerContext;
use crate::runtime::dispatcher::TaskDispatcher;
use crate::runtime::failure::TaskFailure;

/// Connector worker process for one provider.
///
/// The loop is provider-neutral: the provider only appears in the configuration load and the
/// connector built into the context. One binary instantiates one provider, which keeps the task
/// namespace closed.
pub struct Worker<P: Provider> {
    provider: PhantomData<P>,
}

impl<P: Provider> Worker<P> {
    /// Creates a worker for `P`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            provider: PhantomData,
        }
    }

    /// Runs the claim/execute/result loop until shutdown.
    pub async fn run(&self) -> i32 {
        logging::Logging.init("info");
        match self.run_until_shutdown().await {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("connector-{} failed: {error}", P::ID);
                1
            }
        }
    }

    async fn run_until_shutdown(&self) -> Result<(), errors::AppError> {
        let config = ConnectorConfig::load::<P>()?;
        let poll_interval = Duration::from_millis(config.worker().worker.poll_interval_ms);
        let context = WorkerContext::build::<P>(config)?;
        context.publish().await?;
        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {
                    tracing::info!("connector worker shutdown requested");
                    return Ok(());
                }
                _ = tokio::time::sleep(poll_interval) => {}
            }
            self.tick(&context).await?;
        }
    }

    async fn tick(&self, context: &WorkerContext) -> Result<(), errors::AppError> {
        let settings = context.config().worker();
        let engine = settings.worker.engine_url.trim_end_matches('/');
        let mut request = context
            .client()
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
            tracing::info!(task_id = %task.id, task_type = %task.task_type, "claimed connector task");
            let result = match self.execute(context, &task).await {
                Ok(output_ciphertext) => {
                    context
                        .mapper()
                        .success(&task.id, output_ciphertext, &task.result_key_id)?
                }
                Err(TaskFailure::Connector(error)) => {
                    tracing::warn!(
                        task_id = %task.id,
                        code = %error.code(),
                        retryable = error.retryable(),
                        "connector operation failed"
                    );
                    context
                        .mapper()
                        .connector_failure(&task.id, &task.result_key_id)?
                }
                Err(TaskFailure::Pipeline(error)) => {
                    tracing::warn!(task_id = %task.id, error = %error, "connector task failed");
                    context.mapper().failure(&task.id, &task.result_key_id)?
                }
            };
            self.post_result(context, engine, &task, &result).await?;
        }
        Ok(())
    }

    async fn execute(
        &self,
        context: &WorkerContext,
        task: &TaskView,
    ) -> Result<String, TaskFailure> {
        if task.result_key_id.trim().is_empty() {
            return Err(errors::AppError::bad_request("task has no result key id").into());
        }
        let connector_id = context.connector().manifest().id();
        let ciphertext = Self::select_input(&task.input_ciphertext, connector_id)?;
        let (_session_id, plaintext, _session) =
            context.responder().open(context.identity(), &ciphertext)?;
        let request: ConnectorRequest =
            serde_json::from_str(&plaintext).map_err(errors::AppError::from)?;
        let response = if task.task_type == format!("{connector_id}.sync") {
            if !P::SUPPORTS_SYNC {
                return Err(errors::AppError::bad_request(format!(
                    "unsupported task type: {}",
                    task.task_type
                ))
                .into());
            }
            context.connector().sync(&request).await?
        } else if task.task_type == format!("{connector_id}.payout_cancel") {
            if !P::SUPPORTS_PAYOUT_CANCEL {
                return Err(errors::AppError::bad_request(format!(
                    "unsupported task type: {}",
                    task.task_type
                ))
                .into());
            }
            context.connector().cancel_payout(&request).await?
        } else {
            let operation = Operation::from_task_type(connector_id, &task.task_type)
                .filter(|operation| P::OPERATIONS.contains(operation))
                .ok_or_else(|| {
                    errors::AppError::bad_request(format!(
                        "unsupported task type: {}",
                        task.task_type
                    ))
                })?;
            TaskDispatcher::dispatch(context.connector().as_ref(), operation, &request).await?
        };
        let output = serde_json::to_string(&response).map_err(errors::AppError::internal)?;
        let ciphertext = context
            .encryptor()
            .seal(context.client(), &task.result_key_id, &output)
            .await?;
        Ok(ciphertext)
    }

    /// Selects the ciphertext this connector should decrypt.
    ///
    /// A valid [`ConnectorEnvelope`] is unwrapped to the entry matching `connector_id`.
    /// Missing entries are a connector failure so the result carries `CONNECTOR_ERROR`.
    /// Anything that is not a valid envelope is treated as a raw `PreKeyMessage` for
    /// backward compatibility.
    fn select_input(input: &str, connector_id: &str) -> Result<String, TaskFailure> {
        match ConnectorEnvelope::decode(input) {
            Ok(envelope) if envelope.validate().is_ok() => {
                let sealed = envelope.for_connector(connector_id).map_err(|_| {
                    TaskFailure::Connector(ConnectorError::new(
                        "connector_envelope_missing",
                        "envelope has no ciphertext for the configured connector",
                        false,
                    ))
                })?;
                Ok(sealed.to_owned())
            }
            _ => Ok(input.to_owned()),
        }
    }

    async fn post_result(
        &self,
        context: &WorkerContext,
        engine: &str,
        task: &TaskView,
        result: &ResultRequest,
    ) -> Result<(), errors::AppError> {
        let worker_id = &context.config().worker().worker.id;
        let response = context
            .client()
            .post(format!("{engine}/v1/tasks/{}/result", task.id))
            .header("x-worker-id", worker_id)
            .json(result)
            .send()
            .await
            .map_err(|error| {
                errors::AppError::request(errors::ErrorKind::Unavailable, error.to_string())
            })?;
        if !response.status().is_success() {
            tracing::warn!(
                task_id = %task.id,
                status = %response.status(),
                "connector result rejected"
            );
        }
        Ok(())
    }
}

impl<P: Provider> Default for Worker<P> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use contracts::ConnectorEnvelope;
    use signal::PreKeyMessage;

    use crate::providers::adyen::Adyen;
    use crate::runtime::failure::TaskFailure;
    use crate::runtime::worker::Worker;

    type Subject = Worker<Adyen>;

    fn envelope_with(entries: [(&str, &str); 2]) -> String {
        let connectors = entries
            .into_iter()
            .map(|(id, message)| (id.to_owned(), message.to_owned()))
            .collect::<BTreeMap<_, _>>();
        ConnectorEnvelope::new("routing-ciphertext", "routing-key", connectors)
            .encode()
            .expect("envelope")
    }

    #[test]
    fn envelope_input_selects_the_adyen_message() {
        let input = envelope_with([
            ("adyen", "adyen-sealed-ciphertext"),
            ("checkout", "checkout-sealed-ciphertext"),
        ]);

        let selected = Subject::select_input(&input, "adyen").expect("adyen entry");
        assert_eq!(selected, "adyen-sealed-ciphertext");
    }

    #[test]
    fn missing_entry_is_a_connector_failure() {
        let input = envelope_with([
            ("checkout", "checkout-sealed-ciphertext"),
            ("braintree", "braintree-sealed-ciphertext"),
        ]);

        let failure = Subject::select_input(&input, "adyen").expect_err("missing entry");
        match failure {
            TaskFailure::Connector(error) => {
                assert_eq!(error.code(), "connector_envelope_missing");
                assert!(!error.retryable());
            }
            TaskFailure::Pipeline(_) => panic!("missing entry must be a connector failure"),
        }
    }

    #[test]
    fn raw_prekey_input_is_used_directly() {
        let raw = PreKeyMessage::new("session-1", "aWRlbnRpdHk=", "ZXBoZW1lcmFs", "ZW52ZWxvcGU=")
            .encode()
            .expect("prekey message");

        let selected = Subject::select_input(&raw, "adyen").expect("raw fallback");
        assert_eq!(selected, raw);
    }
}
