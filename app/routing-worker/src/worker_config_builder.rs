use std::path::PathBuf;
use std::time::Duration;

use errors::AppError;

use crate::worker_config::{DEFAULT_RULES_PATH, DEV_SECRET, WorkerConfig};

/// Builder for [`WorkerConfig`].
///
/// Defaults are usable in development: a loopback engine URL, the development secret, and the
/// checked-in rules file. Production deployments set the worker id, engine URL, and secret from
/// `APP_*` environment variables through [`WorkerConfig::from_settings`].
#[derive(Clone)]
pub struct WorkerConfigBuilder {
    worker_id: String,
    engine_url: String,
    api_token: String,
    secret: Vec<u8>,
    poll_interval: Duration,
    rules_path: PathBuf,
}

impl Default for WorkerConfigBuilder {
    fn default() -> Self {
        Self {
            worker_id: "routing-worker-1".to_owned(),
            engine_url: "http://127.0.0.1:8080".to_owned(),
            api_token: String::new(),
            secret: DEV_SECRET.to_vec(),
            poll_interval: Duration::from_millis(500),
            rules_path: PathBuf::from(DEFAULT_RULES_PATH),
        }
    }
}

impl WorkerConfigBuilder {
    /// Sets the worker identifier.
    #[must_use]
    pub fn worker_id(mut self, worker_id: impl Into<String>) -> Self {
        self.worker_id = worker_id.into();
        self
    }

    /// Sets the control-plane base URL.
    #[must_use]
    pub fn engine_url(mut self, engine_url: impl Into<String>) -> Self {
        self.engine_url = engine_url.into();
        self
    }

    /// Sets the bearer token used for administrative routes.
    #[must_use]
    pub fn api_token(mut self, api_token: impl Into<String>) -> Self {
        self.api_token = api_token.into();
        self
    }

    /// Sets the shared webhook and control token secret.
    #[must_use]
    pub fn secret(mut self, secret: impl AsRef<[u8]>) -> Self {
        self.secret = secret.as_ref().to_vec();
        self
    }

    /// Sets the delay between claim polls.
    #[must_use]
    pub fn poll_interval(mut self, poll_interval: Duration) -> Self {
        self.poll_interval = poll_interval;
        self
    }

    /// Sets the local routing rules file path.
    #[must_use]
    pub fn rules_path(mut self, rules_path: impl Into<PathBuf>) -> Self {
        self.rules_path = rules_path.into();
        self
    }

    /// Validates and builds the configuration.
    pub fn build(self) -> Result<WorkerConfig, AppError> {
        if self.worker_id.trim().is_empty() {
            return Err(AppError::Configuration(
                "worker id must not be empty".to_owned(),
            ));
        }
        if self.engine_url.trim().is_empty() {
            return Err(AppError::Configuration(
                "engine url must not be empty".to_owned(),
            ));
        }
        if self.secret.len() < 16 {
            return Err(AppError::Configuration(
                "routing worker secret must be at least 16 bytes".to_owned(),
            ));
        }
        if self.poll_interval.is_zero() {
            return Err(AppError::Configuration(
                "poll interval must be greater than zero".to_owned(),
            ));
        }
        if self.rules_path.as_os_str().is_empty() {
            return Err(AppError::Configuration(
                "routing rules path must not be empty".to_owned(),
            ));
        }
        Ok(WorkerConfig::from_parts(
            self.worker_id,
            self.engine_url,
            self.api_token,
            self.secret,
            self.poll_interval,
            self.rules_path,
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::WorkerConfigBuilder;

    #[test]
    fn defaults_build_a_usable_config() {
        let config = WorkerConfigBuilder::default().build().expect("config");
        assert_eq!(config.worker_id(), "routing-worker-1");
        assert_eq!(config.rules_path().to_string_lossy(), "routing-rules.json");
        assert!(config.secret().len() >= 16);
    }

    #[test]
    fn short_secret_is_rejected() {
        assert!(
            WorkerConfigBuilder::default()
                .secret(b"short".as_slice())
                .build()
                .is_err()
        );
    }

    #[test]
    fn zero_poll_interval_is_rejected() {
        assert!(
            WorkerConfigBuilder::default()
                .poll_interval(Duration::ZERO)
                .build()
                .is_err()
        );
    }

    #[test]
    fn empty_worker_id_is_rejected() {
        assert!(
            WorkerConfigBuilder::default()
                .worker_id("")
                .build()
                .is_err()
        );
    }
}
