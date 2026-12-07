use database::DatabaseBuilder;
use errors::AppError;

use crate::analytics_config::AnalyticsConfig;
use crate::rollup_store::RollupStore;

/// Analytics replica process: rebuilds daily counters on an interval.
#[derive(Debug, Default, Clone, Copy)]
pub struct AnalyticsApp;

impl AnalyticsApp {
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
                eprintln!("analytics-worker failed: {error}");
                1
            }
        }
    }

    async fn run_until_shutdown(&self) -> Result<(), AppError> {
        let config = AnalyticsConfig::from_env()?;
        let database = DatabaseBuilder::new(config.database_url()).build()?;
        database.migrate().await?;
        let store = RollupStore::new(database.connection().clone());
        let interval = config.interval();
        tracing::info!(
            interval_ms = interval.as_millis(),
            "analytics replica ready"
        );
        loop {
            let written = store.refresh().await?;
            tracing::info!(rows = written, "analytics rollup refreshed");
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {
                    tracing::info!("analytics shutdown requested");
                    return Ok(());
                }
                _ = tokio::time::sleep(interval) => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::AnalyticsApp;

    #[test]
    fn construction_is_infallible() {
        assert_eq!(format!("{:?}", AnalyticsApp::new()), "AnalyticsApp");
    }
}
