use std::time::Duration;

use errors::AppError;

/// Runtime configuration for the analytics replica.
pub struct AnalyticsConfig {
    database_url: String,
    interval: Duration,
}

impl AnalyticsConfig {
    /// Reads the configuration from the environment.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when the database URL is missing or the interval is malformed.
    pub fn from_env() -> Result<Self, AppError> {
        let database_url = std::env::var("APP_DATABASE_URL")
            .map_err(|_| AppError::Configuration("APP_DATABASE_URL is required".to_owned()))?;
        let interval = match std::env::var("APP_ANALYTICS_INTERVAL_MS") {
            Ok(value) => value.trim().parse::<u64>().map_err(|_| {
                AppError::Configuration("APP_ANALYTICS_INTERVAL_MS must be a number".to_owned())
            })?,
            Err(_) => 5_000,
        };
        Ok(Self {
            database_url,
            interval: Duration::from_millis(interval.max(1)),
        })
    }

    /// Control database URL.
    #[must_use]
    pub fn database_url(&self) -> &str {
        &self.database_url
    }

    /// Delay between rollup passes.
    #[must_use]
    pub fn interval(&self) -> Duration {
        self.interval
    }
}

impl std::fmt::Debug for AnalyticsConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnalyticsConfig")
            .field("database_url", &"<redacted>")
            .field("interval", &self.interval)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::analytics_config::AnalyticsConfig;

    #[test]
    fn debug_redacts_the_database_url() {
        let config = AnalyticsConfig {
            database_url: "postgres://user:secret@db/omni".to_owned(),
            interval: std::time::Duration::from_secs(5),
        };
        let rendered = format!("{config:?}");
        assert!(!rendered.contains("secret@db"));
        assert!(rendered.contains("<redacted>"));
    }
}
