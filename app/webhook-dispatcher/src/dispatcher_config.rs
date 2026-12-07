use std::sync::Arc;
use std::time::Duration;

use crypto::{Cipher, SecretKey};
use errors::AppError;
use settings::{ConfigSource, EnvBindings};

use crate::endpoint::Endpoint;

/// Runtime configuration for the merchant webhook relay.
///
/// Values come from the process environment so deployment stays declarative. The database URL is
/// required; the fallback endpoint is optional and only used when a merchant has no row in
/// `merchant_webhook_endpoints`, which is how single-merchant deployments run.
#[derive(Clone)]
pub struct DispatcherConfig {
    database_url: String,
    poll_interval: Duration,
    max_attempts: u32,
    backoff: Duration,
    fallback: Option<Endpoint>,
    cipher: Option<Arc<Cipher>>,
}

impl DispatcherConfig {
    const ENV_BINDINGS: EnvBindings = &[
        ("database_url", "APP_DATABASE_URL"),
        ("poll_interval_ms", "APP_WEBHOOK_POLL_MS"),
        ("max_attempts", "APP_WEBHOOK_MAX_ATTEMPTS"),
        ("backoff_ms", "APP_WEBHOOK_BACKOFF_MS"),
        ("merchant_webhook_url", "APP_MERCHANT_WEBHOOK_URL"),
        ("merchant_webhook_secret", "APP_MERCHANT_WEBHOOK_SECRET"),
        ("encryption_key", "APP_WEBHOOK_ENCRYPTION_KEY"),
    ];

    /// Reads the configuration from the environment.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for a missing database URL, a malformed number, a partial
    /// fallback endpoint, or a non-absolute fallback URL.
    pub fn from_env() -> Result<Self, AppError> {
        Self::from_source(&ConfigSource::from_layers(
            "webhook_dispatcher",
            Self::ENV_BINDINGS,
        )?)
    }

    fn from_source(source: &ConfigSource) -> Result<Self, AppError> {
        let database_url = source.required_text("database_url", "APP_DATABASE_URL")?;
        let poll_interval = source.number::<u64>("poll_interval_ms", "APP_WEBHOOK_POLL_MS", 500)?;
        let max_attempts = source.number::<u64>("max_attempts", "APP_WEBHOOK_MAX_ATTEMPTS", 5)?;
        let backoff = source.number::<u64>("backoff_ms", "APP_WEBHOOK_BACKOFF_MS", 250)?;
        let fallback = match (
            source.optional_text("merchant_webhook_url"),
            source.optional_text("merchant_webhook_secret"),
        ) {
            (Some(url), Some(secret)) => Some(Endpoint::from_fallback(url, secret)?),
            (None, None) => None,
            _ => {
                return Err(AppError::Configuration(
                    "APP_MERCHANT_WEBHOOK_URL and APP_MERCHANT_WEBHOOK_SECRET must be set together"
                        .to_owned(),
                ));
            }
        };
        let cipher = match source.optional_text("encryption_key") {
            Some(key) => Some(Arc::new(Cipher::new(&SecretKey::from_base64(key.trim())?))),
            None => None,
        };
        Ok(Self {
            database_url,
            poll_interval: Duration::from_millis(poll_interval.max(1)),
            max_attempts: u32::try_from(max_attempts).unwrap_or(u32::MAX).max(1),
            backoff: Duration::from_millis(backoff),
            fallback,
            cipher,
        })
    }

    /// Control database URL.
    #[must_use]
    pub fn database_url(&self) -> &str {
        &self.database_url
    }

    /// Delay between drain passes.
    #[must_use]
    pub fn poll_interval(&self) -> Duration {
        self.poll_interval
    }

    /// Delivery attempts per event before the event is abandoned.
    #[must_use]
    pub fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Base delay for exponential backoff between attempts.
    #[must_use]
    pub fn backoff(&self) -> Duration {
        self.backoff
    }

    /// Fallback endpoint used when a merchant has no stored endpoint.
    #[must_use]
    pub fn fallback(&self) -> Option<&Endpoint> {
        self.fallback.as_ref()
    }

    /// Cipher used to decrypt stored endpoint URLs and signing secrets.
    #[must_use]
    pub fn cipher(&self) -> Option<&Arc<Cipher>> {
        self.cipher.as_ref()
    }
}

impl std::fmt::Debug for DispatcherConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DispatcherConfig")
            .field("database_url", &"<redacted>")
            .field("poll_interval", &self.poll_interval)
            .field("max_attempts", &self.max_attempts)
            .field("backoff", &self.backoff)
            .field("fallback", &self.fallback)
            .field("cipher", &self.cipher.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use figment::Figment;
    use figment::providers::Serialized;
    use settings::ConfigSource;

    use crate::dispatcher_config::DispatcherConfig;

    fn defaults() -> Figment {
        Figment::from(Serialized::default("database_url", "postgres://db/omni"))
            .merge(Serialized::default("poll_interval_ms", 500_u64))
            .merge(Serialized::default("max_attempts", 5_u64))
            .merge(Serialized::default("backoff_ms", 250_u64))
    }

    #[test]
    fn defaults_apply_when_only_the_database_is_set() {
        let config =
            DispatcherConfig::from_source(&ConfigSource::from_figment(defaults())).expect("config");
        assert_eq!(
            config.poll_interval(),
            std::time::Duration::from_millis(500)
        );
        assert_eq!(config.max_attempts(), 5);
        assert_eq!(config.backoff(), std::time::Duration::from_millis(250));
        assert!(config.fallback().is_none());
        assert!(config.cipher().is_none());
    }

    #[test]
    fn env_overrides_file_and_defaults() {
        let file = defaults().merge(Serialized::default("poll_interval_ms", 700_u64));
        let environment = file.merge(Serialized::default("poll_interval_ms", 900_u64));
        let config = DispatcherConfig::from_source(&ConfigSource::from_figment(environment))
            .expect("config");
        assert_eq!(
            config.poll_interval(),
            std::time::Duration::from_millis(900)
        );
    }

    #[test]
    fn missing_database_names_the_environment_variable() {
        let error = DispatcherConfig::from_source(&ConfigSource::from_figment(Figment::new()))
            .expect_err("database");
        assert!(error.to_string().contains("APP_DATABASE_URL is required"));
    }

    #[test]
    fn malformed_number_names_the_environment_variable() {
        let figment = defaults().merge(Serialized::default("max_attempts", "many"));
        let error = DispatcherConfig::from_source(&ConfigSource::from_figment(figment))
            .expect_err("attempts");
        assert!(
            error
                .to_string()
                .contains("APP_WEBHOOK_MAX_ATTEMPTS must be a number")
        );
    }

    #[test]
    fn debug_redacts_the_database_url() {
        let config = DispatcherConfig {
            database_url: "postgres://user:secret@db/omni".to_owned(),
            poll_interval: std::time::Duration::from_millis(500),
            max_attempts: 5,
            backoff: std::time::Duration::from_millis(250),
            fallback: None,
            cipher: None,
        };
        let rendered = format!("{config:?}");
        assert!(!rendered.contains("secret@db"));
        assert!(rendered.contains("<redacted>"));
    }
}
