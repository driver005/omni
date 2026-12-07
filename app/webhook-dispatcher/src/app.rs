use std::sync::Arc;

use database::DatabaseBuilder;
use errors::AppError;
use outbox::OutboxDispatcher;
use outbox::PostgresOutboxStore;

use crate::dispatcher_config::DispatcherConfig;
use crate::merchant_webhook_relay::MerchantWebhookRelay;

/// Long-running merchant webhook relay.
///
/// Boots the control database, applies migrations so a fresh deployment works, then drains the
/// outbox from the relay loop until shutdown.
#[derive(Debug, Default, Clone, Copy)]
pub struct RelayApp;

impl RelayApp {
    /// Creates the application.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Runs until shutdown and returns the process exit code.
    pub async fn run(&self) -> i32 {
        logging::Logging.init("info");
        match self.run_until_shutdown().await {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("webhook-dispatcher failed: {error}");
                1
            }
        }
    }

    async fn run_until_shutdown(&self) -> Result<(), AppError> {
        let config = DispatcherConfig::from_env()?;
        let database = DatabaseBuilder::new(config.database_url()).build()?;
        database.migrate().await?;
        let store = Arc::new(PostgresOutboxStore::new(database.connection().clone()));
        let relay = Arc::new(MerchantWebhookRelay::new(
            database.connection().clone(),
            config.clone(),
        ));
        let dispatcher = OutboxDispatcher::builder()
            .store(store)
            .adapter(relay)
            .poll_interval(config.poll_interval())
            .max_attempts(config.max_attempts())
            .build()?;
        tracing::info!(
            poll_interval_ms = config.poll_interval().as_millis(),
            max_attempts = config.max_attempts(),
            fallback_endpoint = config.fallback().is_some(),
            "webhook dispatcher ready"
        );
        let shutdown = async {
            let _ = tokio::signal::ctrl_c().await;
        };
        dispatcher.run_until_cancelled(shutdown).await
    }
}

#[cfg(test)]
mod tests {
    use crate::app::RelayApp;

    #[test]
    fn construction_is_infallible() {
        let app = RelayApp::new();
        assert_eq!(format!("{app:?}"), "RelayApp");
    }
}
