use std::sync::Arc;

use api::{
    ApiConfig, ApiRouter, ApiStateBuilder, BearerAuthorizer, KeyApi, MessageApi, PaymentApi,
    PaymentApiConfig, TaskApi, WorkflowApi,
};
use database::{
    DatabaseBuilder, EngineTaskStore, EngineWorkflowStore, PgKeyStore, PgMessageStore, PgTaskStore,
    PgWorkflowStore,
};
use errors::AppError;
use interfaces::{Clock, IdGenerator};
use logging::Logging;
use orchestrator::{ControlTokenVerifier, Engine};
use routing::RouteTableBuilder;
use settings::SettingsLoader;
use transport::HttpServer;
use utils::{SystemClock, UuidV7};
use webhooks::WebhookSigner;

/// Development fallback secret; production deployments must set `APP_WEBHOOK_SECRET`.
const DEV_SECRET: &[u8] = b"dev-only-secret-not-for-production";

/// Main server process: blind control plane plus the generated REST surface.
#[derive(Debug, Default, Clone, Copy)]
pub struct Server;

impl Server {
    /// Boots settings, storage, engine, routes, then serves until shutdown.
    pub async fn run(&self) -> i32 {
        Logging.init("info");
        match self.boot().await {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("server failed: {error}");
                1
            }
        }
    }

    async fn boot(&self) -> Result<(), AppError> {
        let settings = SettingsLoader::new().load()?;
        if settings.database.url.is_empty() {
            return Err(AppError::Configuration(
                "APP_DATABASE_URL is required for the control database".to_owned(),
            ));
        }
        let secret = if settings.auth.webhook_secret.is_empty() {
            eprintln!("warning: APP_WEBHOOK_SECRET is unset, using the development secret");
            DEV_SECRET.to_vec()
        } else {
            settings.auth.webhook_secret.clone().into_bytes()
        };

        let database = DatabaseBuilder::new(&settings.database.url)
            .with_max_connections(settings.database.max_connections)
            .with_min_connections(settings.database.min_connections)
            .with_acquire_timeout(std::time::Duration::from_secs(
                settings.database.acquire_timeout_seconds,
            ))
            .build()?;
        database.connect().await?;
        database.migrate().await?;

        let config = ApiConfig {
            base_path: "/v1".to_owned(),
            max_ciphertext_bytes: settings.signal.max_ciphertext_bytes,
            max_lease_seconds: 3600,
            ..ApiConfig::default()
        };
        let signer = Arc::new(WebhookSigner::new(&secret)?);
        let verifier = ControlTokenVerifier::new(&secret)?;
        let task_store: Arc<dyn orchestrator::TaskStore> =
            Arc::new(EngineTaskStore::new(database.clone()));
        let workflow_store: Arc<dyn orchestrator::WorkflowStore> =
            Arc::new(EngineWorkflowStore::new(database.clone()));
        let engine = Arc::new(Engine::builder(task_store, workflow_store, verifier).build()?);

        let tasks = Arc::new(TaskApi::new(
            Arc::new(PgTaskStore::new(database.clone())),
            Arc::clone(&signer),
            config.clone(),
        ));
        let ids: Arc<dyn IdGenerator> = Arc::new(UuidV7);
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let messages = Arc::new(MessageApi::new(
            Arc::new(PgMessageStore::new(database.clone())),
            Arc::clone(&ids),
            Arc::clone(&clock),
            config.clone(),
        ));
        let keys = Arc::new(KeyApi::new(Arc::new(PgKeyStore::new(database.clone()))));
        let workflows = Arc::new(WorkflowApi::new(Arc::new(PgWorkflowStore::new(
            database.clone(),
        ))));
        let payments = Arc::new(PaymentApi::new(
            database.clone(),
            Arc::clone(&engine),
            Arc::clone(&ids),
            Arc::clone(&clock),
            PaymentApiConfig::from_env(),
        ));

        let state = Arc::new(
            ApiStateBuilder::new()
                .tasks(tasks)
                .messages(messages)
                .keys(keys)
                .workflows(workflows)
                .payments(payments)
                .engine(engine)
                .authorizer(Arc::new(BearerAuthorizer::new(
                    settings.auth.api_token.clone(),
                )))
                .ids(ids)
                .clock(clock)
                .config(config.clone())
                .build()?,
        );

        let router = ApiRouter::new(Arc::clone(&state), config)
            .install(RouteTableBuilder::new())
            .freeze();
        let handle = HttpServer::from_settings(&settings.server)?
            .start(router)
            .await?;
        tracing::info!(address = %handle.local_addr(), "server listening");

        tokio::signal::ctrl_c().await.map_err(AppError::internal)?;
        tracing::info!("shutdown requested");
        handle.shutdown().await
    }
}
