use std::sync::Arc;
use std::time::Duration;

use connector_authorize_net::AuthorizeNetConnector;
use errors::AppError;
use orchestrator::ControlTokenVerifier;
use webhooks::WebhookSigner;

use crate::config::ConnectorConfig;
use crate::result_encryptor::ResultEncryptor;
use crate::result_mapper::ResultMapper;
use crate::session_responder::SessionResponder;
use crate::worker_identity::WorkerIdentity;

/// Development fallback secret; production deployments must set `APP_WEBHOOK_SECRET`.
const DEV_SECRET: &[u8] = b"dev-only-secret-not-for-production";

/// Shared state for one connector-worker process.
///
/// The context owns the HTTP client, Signal identity, Authorize.net connector, and the two
/// signed result paths. It deliberately has no `Debug` implementation because it holds key
/// material.
pub struct WorkerContext {
    client: reqwest::Client,
    mapper: Arc<ResultMapper>,
    config: ConnectorConfig,
    identity: Arc<WorkerIdentity>,
    responder: SessionResponder,
    encryptor: ResultEncryptor,
    connector: Arc<AuthorizeNetConnector>,
}

impl WorkerContext {
    /// Builds the HTTP client, Signal identity, Authorize.net connector, and result mapper.
    pub fn build(config: ConnectorConfig) -> Result<Self, AppError> {
        let settings = config.worker();
        let secret = if settings.worker.webhook_secret.is_empty() {
            DEV_SECRET.to_vec()
        } else {
            settings.worker.webhook_secret.clone().into_bytes()
        };
        let signer = Arc::new(WebhookSigner::new(&secret)?);
        let verifier = Arc::new(ControlTokenVerifier::new(&secret)?);
        let mapper = Arc::new(ResultMapper::new(signer, verifier));
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(AppError::internal)?;
        let identity = Arc::new(WorkerIdentity::generate(settings.worker.id.clone())?);
        let authorize_net = config.authorize_net();
        let connector = AuthorizeNetConnector::builder(
            authorize_net.api_login_id.clone(),
            authorize_net.transaction_key.clone(),
        )
        .base_url(authorize_net.base_url.clone())
        .sandbox(authorize_net.sandbox)
        .build()
        .map_err(|error| {
            AppError::Configuration(format!("authorize-net connector: {}", error.code()))
        })?;
        let responder = SessionResponder::new();
        let encryptor = ResultEncryptor::new(
            Arc::clone(&identity),
            settings.worker.engine_url.as_str(),
            settings.auth.api_token.as_str(),
        );
        Ok(Self {
            client,
            mapper,
            config,
            identity,
            responder,
            encryptor,
            connector: Arc::new(connector),
        })
    }

    /// Publishes the public prekey bundle with the configured key id.
    pub async fn publish(&self) -> Result<(), AppError> {
        let settings = self.config.worker();
        self.identity
            .publish(
                &self.client,
                &settings.worker.engine_url,
                &settings.auth.api_token,
            )
            .await
    }

    /// HTTP client used for claims, bundle fetches, and result posts.
    #[must_use]
    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }

    /// Signed result envelope builder.
    #[must_use]
    pub fn mapper(&self) -> &ResultMapper {
        &self.mapper
    }

    /// Loaded configuration.
    #[must_use]
    pub fn config(&self) -> &ConnectorConfig {
        &self.config
    }

    /// Worker Signal identity, including private halves.
    #[must_use]
    pub fn identity(&self) -> &WorkerIdentity {
        &self.identity
    }

    /// Inbound prekey responder.
    #[must_use]
    pub fn responder(&self) -> &SessionResponder {
        &self.responder
    }

    /// Outbound result encryptor.
    #[must_use]
    pub fn encryptor(&self) -> &ResultEncryptor {
        &self.encryptor
    }

    /// Authorize.net connector.
    #[must_use]
    pub fn connector(&self) -> &AuthorizeNetConnector {
        &self.connector
    }
}
