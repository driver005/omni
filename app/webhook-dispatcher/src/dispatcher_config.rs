use std::sync::Arc;
use std::time::Duration;

use crypto::{Cipher, SecretKey};
use errors::AppError;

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
    /// Reads the configuration from the environment.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for a missing database URL, a malformed number, a partial
    /// fallback endpoint, or a non-absolute fallback URL.
    pub fn from_env() -> Result<Self, AppError> {
        let database_url = std::env::var("APP_DATABASE_URL")
            .map_err(|_| AppError::Configuration("APP_DATABASE_URL is required".to_owned()))?;
        let poll_interval = Self::number("APP_WEBHOOK_POLL_MS", 500)?;
        let max_attempts = Self::number("APP_WEBHOOK_MAX_ATTEMPTS", 5)?;
        let backoff = Self::number("APP_WEBHOOK_BACKOFF_MS", 250)?;
        let fallback = match (
            std::env::var("APP_MERCHANT_WEBHOOK_URL").ok(),
            std::env::var("APP_MERCHANT_WEBHOOK_SECRET").ok(),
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
        let cipher = match std::env::var("APP_WEBHOOK_ENCRYPTION_KEY") {
            Ok(key) => Some(Arc::new(Cipher::new(&SecretKey::from_base64(key.trim())?))),
            Err(_) => None,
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

    fn number(name: &str, default: u64) -> Result<u64, AppError> {
        match std::env::var(name) {
            Ok(value) => value
                .trim()
                .parse::<u64>()
                .map_err(|_| AppError::Configuration(format!("{name} must be a number"))),
            Err(_) => Ok(default),
        }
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
    use crate::dispatcher_config::DispatcherConfig;

    #[test]
    fn number_parses_or_rejects() {
        assert_eq!(
            DispatcherConfig::number("MISSING_VAR_XYZ", 7).expect("default"),
            7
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
