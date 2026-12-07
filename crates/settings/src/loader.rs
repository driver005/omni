use std::path::{Path, PathBuf};

use errors::AppError;
use figment::Figment;
use figment::providers::{Env, Format, Serialized, Toml};

use crate::settings::Settings;

/// Loads [`Settings`] from defaults, an optional TOML file, then environment overrides.
#[derive(Debug, Clone)]
pub struct SettingsLoader {
    path: Option<PathBuf>,
    env_prefix: String,
    figment: Option<Figment>,
}

impl Default for SettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
            env_prefix: "APP".to_owned(),
            figment: None,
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

    /// Replaces file and environment discovery with already layered data.
    ///
    /// Tests and embedders use this to inject a fixed [`Figment`] instead of mutating the
    /// process environment.
    #[must_use]
    pub fn with_figment(mut self, figment: Figment) -> Self {
        self.figment = Some(figment);
        self
    }

    /// Loads and validates the configuration.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when the file cannot be read or parsed, a value has the
    /// wrong type, or validation fails.
    pub fn load(&self) -> Result<Settings, AppError> {
        let figment = match &self.figment {
            Some(figment) => figment.clone(),
            None => self.figment()?,
        };
        let settings: Settings = figment
            .extract()
            .map_err(|error| AppError::Configuration(error.to_string()))?;
        self.validate(&settings)?;
        Ok(settings)
    }

    fn figment(&self) -> Result<Figment, AppError> {
        let mut figment = Figment::from(Serialized::defaults(Settings::default()));
        if let Some(path) = &self.path
            && path.exists()
        {
            figment = figment.merge(Toml::file_exact(path));
        }
        Ok(self.apply_env(figment))
    }

    fn apply_env(&self, figment: Figment) -> Figment {
        let prefix = format!("{}_", self.env_prefix);
        let mut figment = figment;
        for (key, value) in Env::prefixed(&prefix)
            .filter_map(|name| Self::env_key(name.as_str()).map(Into::into))
            .iter()
        {
            figment = figment.merge(Serialized::default(key.as_str(), value));
        }
        if let Some(secret) = Self::variable(&prefix, "WEBHOOK_SECRET") {
            figment = figment.merge(Serialized::default("worker.webhook_secret", secret));
        }
        if let Some(task_types) = Self::variable(&prefix, "WORKER_TASK_TYPES") {
            figment = figment.merge(Serialized::default(
                "worker.task_types",
                Self::split_list(&task_types),
            ));
        }
        figment
    }

    fn env_key(name: &str) -> Option<&'static str> {
        match name {
            "BIND" => Some("server.bind"),
            "TLS_CERT" => Some("server.cert_path"),
            "TLS_KEY" => Some("server.key_path"),
            "DATABASE_URL" => Some("database.url"),
            "WORKER_DATABASE_URL" => Some("worker.database_url"),
            "ENGINE_URL" => Some("worker.engine_url"),
            "WORKER_ID" => Some("worker.id"),
            "WEBHOOK_SECRET" => Some("auth.webhook_secret"),
            "API_TOKEN" => Some("auth.api_token"),
            _ => None,
        }
    }

    fn variable(prefix: &str, name: &str) -> Option<String> {
        std::env::var(format!("{prefix}{name}")).ok()
    }

    fn split_list(value: &str) -> Vec<String> {
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect()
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

#[cfg(test)]
mod tests {
    use figment::Figment;
    use figment::providers::Serialized;

    use super::SettingsLoader;
    use crate::settings::Settings;

    fn layered(file: Settings, environment: &[(&str, &str)]) -> Figment {
        let mut figment = Figment::from(Serialized::defaults(Settings::default()))
            .merge(Serialized::defaults(file));
        for (key, value) in environment {
            figment = figment.merge(Serialized::default(key, *value));
        }
        figment
    }

    #[test]
    fn defaults_are_used_when_nothing_is_configured() {
        let settings = SettingsLoader::new()
            .with_figment(Figment::from(Serialized::defaults(Settings::default())))
            .load()
            .expect("defaults");
        assert_eq!(settings.server.bind, "0.0.0.0:8080");
        assert_eq!(settings.database.max_connections, 16);
        assert_eq!(settings.worker.id, "worker-1");
        assert_eq!(settings.worker.task_types, vec!["echo".to_owned()]);
    }

    #[test]
    fn file_section_overrides_defaults_and_env_overrides_file() {
        let mut file = Settings::default();
        file.server.bind = "0.0.0.0:7000".to_owned();
        file.database.url = "postgres://file/db".to_owned();
        let settings = SettingsLoader::new()
            .with_figment(layered(file, &[("server.bind", "0.0.0.0:9000")]))
            .load()
            .expect("layered");
        assert_eq!(settings.server.bind, "0.0.0.0:9000");
        assert_eq!(settings.database.url, "postgres://file/db");
        assert_eq!(settings.worker.concurrency, 4);
    }

    #[test]
    fn validation_rejects_a_half_configured_tls_pair() {
        let error = SettingsLoader::new()
            .with_figment(layered(
                Settings::default(),
                &[("server.cert_path", "cert.pem")],
            ))
            .load()
            .expect_err("half tls");
        assert!(
            error
                .to_string()
                .contains("server.cert_path and server.key_path must be set together")
        );
    }

    #[test]
    fn validation_rejects_zero_worker_concurrency() {
        let error = SettingsLoader::new()
            .with_figment(
                layered(Settings::default(), &[])
                    .merge(Serialized::default("worker.concurrency", 0_u64)),
            )
            .load()
            .expect_err("zero concurrency");
        assert!(
            error
                .to_string()
                .contains("worker.concurrency must be greater than zero")
        );
    }
}
