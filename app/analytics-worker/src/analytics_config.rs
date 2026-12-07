use std::time::Duration;

use errors::AppError;
use settings::{ConfigSource, EnvBindings};

/// Runtime configuration for the analytics replica.
pub struct AnalyticsConfig {
    database_url: String,
    interval: Duration,
}

impl AnalyticsConfig {
    const ENV_BINDINGS: EnvBindings = &[
        ("database_url", "APP_DATABASE_URL"),
        ("interval_ms", "APP_ANALYTICS_INTERVAL_MS"),
    ];

    /// Reads the configuration from the environment.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when the database URL is missing or the interval is malformed.
    pub fn from_env() -> Result<Self, AppError> {
        Self::from_source(&ConfigSource::from_layers("analytics", Self::ENV_BINDINGS)?)
    }

    fn from_source(source: &ConfigSource) -> Result<Self, AppError> {
        let database_url = source.required_text("database_url", "APP_DATABASE_URL")?;
        let interval = source.number::<u64>("interval_ms", "APP_ANALYTICS_INTERVAL_MS", 5_000)?;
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
    use figment::Figment;
    use figment::providers::Serialized;
    use settings::ConfigSource;

    use crate::analytics_config::AnalyticsConfig;

    fn defaults() -> Figment {
        Figment::from(Serialized::default("database_url", "postgres://db/omni"))
            .merge(Serialized::default("interval_ms", 5_000_u64))
    }

    #[test]
    fn defaults_apply_when_only_the_database_is_set() {
        let config =
            AnalyticsConfig::from_source(&ConfigSource::from_figment(defaults())).expect("config");
        assert_eq!(config.interval(), std::time::Duration::from_secs(5));
    }

    #[test]
    fn env_overrides_file_and_defaults() {
        let file = defaults().merge(Serialized::default("interval_ms", 7_000_u64));
        let environment = file.merge(Serialized::default("interval_ms", 9_000_u64));
        let config =
            AnalyticsConfig::from_source(&ConfigSource::from_figment(environment)).expect("config");
        assert_eq!(config.interval(), std::time::Duration::from_millis(9_000));
    }

    #[test]
    fn missing_database_names_the_environment_variable() {
        let error = AnalyticsConfig::from_source(&ConfigSource::from_figment(Figment::new()))
            .expect_err("database");
        assert!(error.to_string().contains("APP_DATABASE_URL is required"));
    }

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
