use std::sync::Arc;
use std::time::Duration;

use contracts::{
    ClaimRequest, ClaimResponse, ConnectorEnvelope, ControlToken, ResultRequest, TaskView,
};
use errors::{AppError, ErrorKind};
use orchestrator::ControlTokenVerifier;
use routing_engine::{ConnectorSlot, RoutingContext, RoutingDecision, RoutingEngine, RuleSet};
use settings::SettingsLoader;
use webhooks::WebhookSigner;

use crate::result_encryptor::ResultEncryptor;
use crate::rule_source::RuleSource;
use crate::session_responder::SessionResponder;
use crate::slot_registry::SlotRegistry;
use crate::worker_config::WorkerConfig;
use crate::worker_identity::WorkerIdentity;

/// Routing worker process: claims `route.decide` tasks and returns one signed branch.
///
/// Task input is either a [`ConnectorEnvelope`] (routing ciphertext plus one sealed message per
/// candidate connector) or a legacy raw `PreKeyMessage`. In both cases the routing plaintext is
/// decrypted in-process, evaluated against the local rule set, and dropped. Only the selected
/// branch index leaves the worker, inside a signed [`ControlToken`]; the result payload is the
/// encrypted `{}` placeholder.
pub struct RoutingWorker {
    config: WorkerConfig,
    engine: RoutingEngine,
    slots: Vec<ConnectorSlot>,
    identity: Arc<WorkerIdentity>,
    signer: WebhookSigner,
    verifier: ControlTokenVerifier,
    encryptor: ResultEncryptor,
    responder: SessionResponder,
}

impl RoutingWorker {
    /// Task type this worker claims.
    pub const TASK_TYPE: &'static str = "route.decide";

    /// Builds a worker from configuration and a validated rule set.
    ///
    /// Fails when the rules reference no named connector, when the secret is too short, or when
    /// the signal identity cannot be generated.
    pub fn new(config: WorkerConfig, rules: RuleSet) -> Result<Self, AppError> {
        let slots = SlotRegistry::from_rules(&rules);
        if slots.is_empty() {
            return Err(AppError::Configuration(
                "routing rules reference no connector slots".to_owned(),
            ));
        }
        let engine = RoutingEngine::new(rules);
        let signer = WebhookSigner::new(config.secret())?;
        let verifier = ControlTokenVerifier::new(config.secret())?;
        let identity = Arc::new(WorkerIdentity::generate(config.worker_id())?);
        let encryptor = ResultEncryptor::new(
            Arc::clone(&identity),
            config.engine_url(),
            config.api_token(),
        );
        Ok(Self {
            config,
            engine,
            slots,
            identity,
            signer,
            verifier,
            encryptor,
            responder: SessionResponder::new(),
        })
    }

    /// Runs the claim/decide/result loop until shutdown.
    pub async fn run() -> i32 {
        logging::Logging.init("info");
        match Self::run_until_shutdown().await {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("routing worker failed: {error}");
                1
            }
        }
    }

    /// Signs the branch index of `decision` into a control token.
    ///
    /// Only the branch index crosses the control plane. The connector id and rule reason stay
    /// local.
    pub fn branch_token(&self, decision: &RoutingDecision) -> Result<ControlToken, AppError> {
        let mut token = ControlToken {
            branch_id: Some(decision.branch_index),
            ..ControlToken::default()
        };
        self.verifier.sign(&mut token)?;
        Ok(token)
    }

    async fn run_until_shutdown() -> Result<(), AppError> {
        let settings = SettingsLoader::new().load()?;
        let config = WorkerConfig::from_settings(&settings)?;
        let rules = RuleSource::new(config.rules_path()).load()?;
        let worker = Self::new(config, rules)?;
        tracing::info!(
            worker_id = %worker.config.worker_id(),
            slots = worker.slots.len(),
            "routing worker ready"
        );
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(AppError::internal)?;
        worker
            .identity
            .publish(
                &client,
                worker.config.engine_url(),
                worker.config.api_token(),
            )
            .await?;

        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {
                    tracing::info!("routing worker shutdown requested");
                    return Ok(());
                }
                _ = tokio::time::sleep(worker.config.poll_interval()) => {}
            }
            worker.tick(&client).await?;
        }
    }

    async fn tick(&self, client: &reqwest::Client) -> Result<(), AppError> {
        let engine_url = self.config.engine_url().trim_end_matches('/');
        let mut request = client
            .post(format!("{engine_url}/v1/tasks/claim"))
            .json(&ClaimRequest {
                worker_id: self.config.worker_id().to_owned(),
                task_types: vec![Self::TASK_TYPE.to_owned()],
                lease_seconds: 30,
                limit: 1,
            });
        if !self.config.api_token().is_empty() {
            request = request.bearer_auth(self.config.api_token());
        }
        let response = request
            .send()
            .await
            .map_err(|error| AppError::request(ErrorKind::Unavailable, error.to_string()))?;
        if !response.status().is_success() {
            return Err(AppError::request(
                ErrorKind::Unavailable,
                format!("claim returned {}", response.status()),
            ));
        }
        let claimed: ClaimResponse = response.json().await.map_err(AppError::internal)?;
        for task in claimed.tasks {
            tracing::info!(task_id = %task.id, "claimed routing task");
            let mut result = match self.execute(client, &task).await {
                Ok(result) => result,
                Err(error) => {
                    let code = error.code();
                    tracing::warn!(task_id = %task.id, code = %code, "routing task failed");
                    self.failure_result(client, &task, &code).await?
                }
            };
            self.signer.sign(&mut result)?;
            self.post_result(client, result).await?;
        }
        Ok(())
    }

    async fn execute(
        &self,
        client: &reqwest::Client,
        task: &TaskView,
    ) -> Result<ResultRequest, AppError> {
        if task.result_key_id.trim().is_empty() {
            return Err(AppError::bad_request("task has no result key id"));
        }
        let (envelope, plaintext) = self.open_routing_input(&task.input_ciphertext)?;
        let decision = self.decide_route(&task.id, &plaintext, envelope.as_ref())?;
        tracing::info!(
            task_id = %task.id,
            branch = decision.branch_index,
            reason = %decision.reason,
            "routing decision"
        );
        let control_token = self.branch_token(&decision)?;
        let output_ciphertext = self
            .encryptor
            .seal(client, &task.result_key_id, "{}")
            .await?;
        Ok(ResultRequest {
            task_id: task.id.clone(),
            success: true,
            output_ciphertext,
            output_key_id: task.result_key_id.clone(),
            control_token: Some(control_token),
            signature: String::new(),
        })
    }

    /// Opens the routing payload from either an envelope or a legacy raw prekey message.
    ///
    /// An envelope is used only when it decodes and validates. Anything else is treated as the
    /// legacy raw `PreKeyMessage`, so existing clients keep working unchanged.
    fn open_routing_input(
        &self,
        input_ciphertext: &str,
    ) -> Result<(Option<ConnectorEnvelope>, String), AppError> {
        let envelope = Self::decode_envelope(input_ciphertext);
        let routing_ciphertext = envelope
            .as_ref()
            .map_or(input_ciphertext, |envelope| envelope.routing_ciphertext());
        let (_session_id, plaintext, _session) =
            self.responder.open(&self.identity, routing_ciphertext)?;
        Ok((envelope, plaintext))
    }

    fn decode_envelope(input_ciphertext: &str) -> Option<ConnectorEnvelope> {
        ConnectorEnvelope::decode(input_ciphertext)
            .ok()
            .filter(|envelope| envelope.validate().is_ok())
    }

    fn decide_route(
        &self,
        task_id: &str,
        plaintext: &str,
        envelope: Option<&ConnectorEnvelope>,
    ) -> Result<RoutingDecision, AppError> {
        let context: RoutingContext = serde_json::from_str(plaintext).map_err(|error| {
            AppError::bad_request(format!("routing context is invalid: {error}"))
        })?;
        let decision = self.engine.decide(&context, &self.slots, task_id)?;
        if let Some(envelope) = envelope {
            Self::require_connector(envelope, decision.connector_id.as_str())?;
        }
        Ok(decision)
    }

    /// Fails when the envelope has no sealed message for the selected connector.
    ///
    /// The machine code is stable and contains no routing data, so it is safe to return and log.
    fn require_connector(envelope: &ConnectorEnvelope, connector_id: &str) -> Result<(), AppError> {
        envelope
            .for_connector(connector_id)
            .map(|_ciphertext| ())
            .map_err(|_| {
                AppError::coded(
                    ErrorKind::Unprocessable,
                    "CONNECTOR_CIPHERTEXT_MISSING",
                    "routing envelope has no ciphertext for the selected connector",
                )
            })
    }

    fn failure_token(&self, error_code: &str) -> Result<ControlToken, AppError> {
        let mut token = ControlToken {
            error_code: Some(error_code.to_owned()),
            ..ControlToken::default()
        };
        self.verifier.sign(&mut token)?;
        Ok(token)
    }

    /// Builds a failed result carrying a signed machine code.
    ///
    /// The server rejects empty result ciphertext, so a placeholder `{}` is sealed to the client
    /// result key when one is present. A sealing failure leaves the ciphertext empty; the signed
    /// error code still identifies the failure to the control plane.
    async fn failure_result(
        &self,
        client: &reqwest::Client,
        task: &TaskView,
        error_code: &str,
    ) -> Result<ResultRequest, AppError> {
        let output_ciphertext = if task.result_key_id.trim().is_empty() {
            String::new()
        } else {
            self.encryptor
                .seal(client, &task.result_key_id, "{}")
                .await
                .unwrap_or_default()
        };
        Ok(ResultRequest {
            task_id: task.id.clone(),
            success: false,
            output_ciphertext,
            output_key_id: task.result_key_id.clone(),
            control_token: Some(self.failure_token(error_code)?),
            signature: String::new(),
        })
    }

    async fn post_result(
        &self,
        client: &reqwest::Client,
        result: ResultRequest,
    ) -> Result<(), AppError> {
        let engine_url = self.config.engine_url().trim_end_matches('/');
        let response = client
            .post(format!("{engine_url}/v1/tasks/{}/result", result.task_id))
            .header("x-worker-id", self.config.worker_id())
            .json(&result)
            .send()
            .await
            .map_err(|error| AppError::request(ErrorKind::Unavailable, error.to_string()))?;
        if !response.status().is_success() {
            tracing::warn!(
                task_id = %result.task_id,
                status = %response.status(),
                "routing result rejected"
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use contracts::ConnectorEnvelope;
    use crypto::{KeyExchange, PublicKey};
    use orchestrator::ControlTokenVerifier;
    use routing_engine::RoutingContext;
    use signal::{PreKeyMessage, Session, StoredSessionBuilder, X3dh};

    use super::RoutingWorker;
    use crate::default_rules::DefaultRules;
    use crate::worker_config::WorkerConfig;
    use crate::worker_identity::WorkerIdentity;

    const SECRET: &[u8] = b"routing-worker-test-secret-0123456789";

    struct Fixtures;

    impl Fixtures {
        fn config() -> WorkerConfig {
            WorkerConfig::builder()
                .worker_id("routing-worker-test")
                .engine_url("http://127.0.0.1:8080")
                .secret(SECRET)
                .rules_path("routing-rules.json")
                .build()
                .expect("config")
        }

        fn worker() -> RoutingWorker {
            RoutingWorker::new(
                Self::config(),
                DefaultRules::build().expect("default rules"),
            )
            .expect("worker")
        }

        fn card_context() -> RoutingContext {
            RoutingContext {
                merchant_id: "merchant-1".to_owned(),
                amount_minor: 2500,
                currency: "USD".to_owned(),
                method: "card".to_owned(),
                country: Some("US".to_owned()),
                network: Some("visa".to_owned()),
                issuer_bin_prefix: Some("424242".to_owned()),
            }
        }

        fn context_json() -> String {
            serde_json::to_string(&Self::card_context()).expect("context json")
        }

        fn seal(worker: &RoutingWorker, plaintext: &str) -> String {
            let initiator = WorkerIdentity::generate("routing-test-client").expect("initiator");
            let exchange = KeyExchange::new();
            let ephemeral = exchange.generate();
            let root = X3dh::new()
                .initiator_secret(initiator.identity(), worker.identity.bundle(), &ephemeral)
                .expect("initiator root");
            let remote = PublicKey::from_base64(&worker.identity.bundle().signed_prekey)
                .expect("signed prekey");
            let mut session = Session::initiator(
                &root,
                StoredSessionBuilder::new("routing-test-session").remote_ratchet(&remote),
            )
            .expect("initiator session");
            let envelope = session.encrypt(plaintext.as_bytes()).expect("encrypt");
            PreKeyMessage::new(
                "routing-test-session",
                initiator.identity().public().encode(),
                exchange.public(&ephemeral).to_base64(),
                envelope,
            )
            .encode()
            .expect("prekey message")
        }

        fn envelope(
            worker: &RoutingWorker,
            routing_ciphertext: String,
            connector_ids: &[&str],
        ) -> ConnectorEnvelope {
            let mut connectors = BTreeMap::new();
            for connector_id in connector_ids {
                connectors.insert(
                    (*connector_id).to_owned(),
                    format!("sealed-for-{connector_id}"),
                );
            }
            ConnectorEnvelope::new(routing_ciphertext, worker.config.worker_id(), connectors)
        }
    }

    #[test]
    fn decision_maps_to_its_slot_and_signed_branch() {
        let worker = Fixtures::worker();
        let decision = worker
            .engine
            .decide(&Fixtures::card_context(), &worker.slots, "task-1")
            .expect("decision");
        let index = usize::try_from(decision.branch_index).expect("branch index");
        assert_eq!(worker.slots[index].id, decision.connector_id);

        let token = worker.branch_token(&decision).expect("control token");
        assert_eq!(token.branch_id, Some(decision.branch_index));
        assert!(!token.mac.is_empty());
    }

    #[test]
    fn control_token_round_trips_and_rejects_tampering() {
        let worker = Fixtures::worker();
        let decision = worker
            .engine
            .decide(&Fixtures::card_context(), &worker.slots, "task-2")
            .expect("decision");
        let verifier = ControlTokenVerifier::new(SECRET).expect("verifier");
        let token = worker.branch_token(&decision).expect("control token");
        verifier.verify(&token).expect("verify");

        let mut tampered = token;
        tampered.branch_id = Some(7);
        assert!(verifier.verify(&tampered).is_err());
    }

    #[test]
    fn wrong_secret_does_not_verify_the_branch_token() {
        let worker = Fixtures::worker();
        let decision = worker
            .engine
            .decide(&Fixtures::card_context(), &worker.slots, "task-3")
            .expect("decision");
        let token = worker.branch_token(&decision).expect("control token");
        let other = ControlTokenVerifier::new("another-secret-0123456789").expect("verifier");
        assert!(other.verify(&token).is_err());
    }

    #[test]
    fn envelope_input_routes_correctly() {
        let worker = Fixtures::worker();
        let plaintext = Fixtures::context_json();
        let routing_ciphertext = Fixtures::seal(&worker, &plaintext);
        let envelope = Fixtures::envelope(&worker, routing_ciphertext, &["stripe", "adyen"]);
        let encoded = envelope.encode().expect("encode envelope");

        let (decoded, opened) = worker.open_routing_input(&encoded).expect("open envelope");
        let decoded = decoded.expect("decoded envelope");
        assert_eq!(decoded.connectors().len(), 2);
        assert_eq!(opened, plaintext);

        let decision = worker
            .decide_route("task-envelope", &opened, Some(&decoded))
            .expect("envelope decision");
        assert!(
            decoded
                .for_connector(decision.connector_id.as_str())
                .is_ok()
        );
        let branch = worker.slots[usize::try_from(decision.branch_index).expect("branch index")]
            .id
            .clone();
        assert_eq!(branch, decision.connector_id);
    }

    #[test]
    fn missing_connector_ciphertext_fails_the_task() {
        let worker = Fixtures::worker();
        let plaintext = Fixtures::context_json();
        let routing_ciphertext = Fixtures::seal(&worker, &plaintext);
        let decision = worker
            .engine
            .decide(&Fixtures::card_context(), &worker.slots, "task-missing")
            .expect("decision");
        let connectors: Vec<&str> = worker
            .slots
            .iter()
            .map(|slot| slot.id.as_str())
            .filter(|connector_id| *connector_id != decision.connector_id.as_str())
            .collect();
        assert!(!connectors.is_empty());
        let envelope = Fixtures::envelope(&worker, routing_ciphertext, &connectors);

        let error = worker
            .decide_route("task-missing", &plaintext, Some(&envelope))
            .expect_err("missing connector ciphertext");
        assert_eq!(error.code(), "CONNECTOR_CIPHERTEXT_MISSING");

        let token = worker
            .failure_token(error.code().as_str())
            .expect("failure token");
        assert_eq!(
            token.error_code.as_deref(),
            Some("CONNECTOR_CIPHERTEXT_MISSING")
        );
        assert!(
            ControlTokenVerifier::new(SECRET)
                .expect("verifier")
                .verify(&token)
                .is_ok()
        );
    }

    #[test]
    fn legacy_raw_prekey_input_still_works() {
        let worker = Fixtures::worker();
        let plaintext = Fixtures::context_json();
        let raw = Fixtures::seal(&worker, &plaintext);

        let (envelope, opened) = worker.open_routing_input(&raw).expect("open raw input");
        assert!(envelope.is_none());
        assert_eq!(opened, plaintext);

        let decision = worker
            .decide_route("task-legacy", &opened, None)
            .expect("legacy decision");
        let branch = worker.slots[usize::try_from(decision.branch_index).expect("branch index")]
            .id
            .clone();
        assert_eq!(branch, decision.connector_id);
        assert!(worker.branch_token(&decision).is_ok());
    }

    #[test]
    fn failure_token_carries_a_signed_machine_code() {
        let worker = Fixtures::worker();
        let token = worker
            .failure_token("CONNECTOR_CIPHERTEXT_MISSING")
            .expect("failure token");
        assert_eq!(
            token.error_code.as_deref(),
            Some("CONNECTOR_CIPHERTEXT_MISSING")
        );
        assert!(
            ControlTokenVerifier::new(SECRET)
                .expect("verifier")
                .verify(&token)
                .is_ok()
        );
    }
}
