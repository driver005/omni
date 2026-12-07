use std::path::{Path, PathBuf};

use errors::AppError;

use crate::settings::Settings;

/// Loads [`Settings`] from defaults, an optional TOML file, then environment overrides.
#[derive(Debug, Clone)]
pub struct SettingsLoader {
    path: Option<PathBuf>,
    env_prefix: String,
}

impl Default for SettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
            env_prefix: "APP".to_owned(),
        }
    }
}

impl SettingsLoader {
    /// Creates a loader using `APP_CONFIG` and the `APP_` prefix.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the configuration file path.
    #[must_use]
    pub fn with_path(mut self, path: impl AsRef<Path>) -> Self {
        self.path = Some(path.as_ref().to_path_buf());
        self
    }

    /// Overrides the environment variable prefix.
    #[must_use]
    pub fn with_env_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.env_prefix = prefix.into();
        self
    }

    /// Loads and validates the configuration.
    pub fn load(&self) -> Result<Settings, AppError> {
        let mut settings = self.layer_file(Settings::default())?;
        self.apply_env(&mut settings);
        self.validate(&settings)?;
        Ok(settings)
    }

    fn layer_file(&self, fallback: Settings) -> Result<Settings, AppError> {
        let Some(path) = self.path.as_ref() else {
            return Ok(fallback);
        };
        if !path.exists() {
            return Ok(fallback);
        }
        let text = std::fs::read_to_string(path)
            .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
        toml::from_str(&text)
            .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))
    }

    fn apply_env(&self, settings: &mut Settings) {
        let read = |key: &str| std::env::var(format!("{}_{}", self.env_prefix, key)).ok();

        if let Some(value) = read("BIND") {
            settings.server.bind = value;
        }
        if let Some(value) = read("TLS_CERT") {
            settings.server.cert_path = value;
        }
        if let Some(value) = read("TLS_KEY") {
            settings.server.key_path = value;
        }
        if let Some(value) = read("DATABASE_URL") {
            settings.database.url = value;
        }
        if let Some(value) = read("WORKER_DATABASE_URL") {
            settings.worker.database_url = value;
        }
        if let Some(value) = read("ENGINE_URL") {
            settings.worker.engine_url = value;
        }
        if let Some(value) = read("WORKER_ID") {
            settings.worker.id = value;
        }
        if let Some(value) = read("WORKER_TASK_TYPES") {
            settings.worker.task_types = value
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_owned)
                .collect();
        }
        if let Some(value) = read("WEBHOOK_SECRET") {
            settings.auth.webhook_secret = value.clone();
            settings.worker.webhook_secret = value;
        }
        if let Some(value) = read("API_TOKEN") {
            settings.auth.api_token = value;
        }
    }

    fn validate(&self, settings: &Settings) -> Result<(), AppError> {
        if settings.worker.concurrency == 0 {
            return Err(AppError::Configuration(
                "worker.concurrency must be greater than zero".to_owned(),
            ));
        }
        let tls_half = settings.server.cert_path.is_empty() != settings.server.key_path.is_empty();
        if tls_half {
            return Err(AppError::Configuration(
                "server.cert_path and server.key_path must be set together".to_owned(),
            ));
        }
        Ok(())
    }
}
