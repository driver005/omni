use std::path::{Path, PathBuf};
use std::time::Duration;

use errors::AppError;
use settings::Settings;

use crate::worker_config_builder::WorkerConfigBuilder;

/// Default path of the routing rules file, relative to the process working directory.
pub const DEFAULT_RULES_PATH: &str = "routing-rules.json";

/// Environment variable that overrides the routing rules file path.
pub const RULES_PATH_ENV: &str = "APP_ROUTING_RULES";

/// Development fallback secret, matching the server's development fallback.
pub(crate) const DEV_SECRET: &[u8] = b"dev-only-secret-not-for-production";

/// Resolved configuration for one routing worker process.
///
/// The control token secret and the webhook secret are the same deployment secret, so the worker
/// signs both with one key. The secret is kept out of `Debug` output.
#[derive(Clone)]
pub struct WorkerConfig {
    worker_id: String,
    engine_url: String,
    api_token: String,
    secret: Vec<u8>,
    poll_interval: Duration,
    rules_path: PathBuf,
}

impl WorkerConfig {
    /// Builds a configuration from process settings and routing-worker environment overrides.
    ///
    /// `APP_ROUTING_RULES` overrides the rules file path. A missing file falls back to the
    /// built-in rule set, so a worker still boots in a fresh checkout.
    pub fn from_settings(settings: &Settings) -> Result<Self, AppError> {
        let rules_path = std::env::var(RULES_PATH_ENV)
            .unwrap_or_else(|_| DEFAULT_RULES_PATH.to_owned())
            .trim()
            .to_owned();
        let secret = if settings.auth.webhook_secret.is_empty() {
            DEV_SECRET.to_vec()
        } else {
            settings.auth.webhook_secret.clone().into_bytes()
        };
        Self::builder()
            .worker_id(settings.worker.id.clone())
            .engine_url(settings.worker.engine_url.clone())
            .api_token(settings.auth.api_token.clone())
            .secret(secret)
            .poll_interval(Duration::from_millis(settings.worker.poll_interval_ms))
            .rules_path(rules_path)
            .build()
    }

    /// Starts a configuration builder.
    #[must_use]
    pub fn builder() -> WorkerConfigBuilder {
        WorkerConfigBuilder::default()
    }

    /// Assembles a configuration from validated parts.
    pub(crate) fn from_parts(
        worker_id: String,
        engine_url: String,
        api_token: String,
        secret: Vec<u8>,
        poll_interval: Duration,
        rules_path: PathBuf,
    ) -> Self {
        Self {
            worker_id,
            engine_url,
            api_token,
            secret,
            poll_interval,
            rules_path,
        }
    }

    /// Stable worker identifier used for claims and prekey publication.
    #[must_use]
    pub fn worker_id(&self) -> &str {
        &self.worker_id
    }

    /// Base URL of the control plane.
    #[must_use]
    pub fn engine_url(&self) -> &str {
        &self.engine_url
    }

    /// Optional bearer token for control-plane administrative routes.
    #[must_use]
    pub fn api_token(&self) -> &str {
        &self.api_token
    }

    /// Shared secret for webhook signatures and control tokens.
    #[must_use]
    pub fn secret(&self) -> &[u8] {
        &self.secret
    }

    /// Delay between claim polls.
    #[must_use]
    pub fn poll_interval(&self) -> Duration {
        self.poll_interval
    }

    /// Path of the local routing rules file.
    #[must_use]
    pub fn rules_path(&self) -> &Path {
        &self.rules_path
    }
}

impl std::fmt::Debug for WorkerConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorkerConfig")
            .field("worker_id", &self.worker_id)
            .field("engine_url", &self.engine_url)
            .field("api_token_set", &!self.api_token.is_empty())
            .field("poll_interval", &self.poll_interval)
            .field("rules_path", &self.rules_path)
            .finish_non_exhaustive()
    }
}
