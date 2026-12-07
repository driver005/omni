//! Shared figment layering for application configuration.

use std::path::PathBuf;

use errors::AppError;
use figment::Figment;
use figment::providers::{Env, Format, Serialized, Toml};
use figment::value::Value;
use serde::de::DeserializeOwned;

/// Pairs of configuration key and environment variable name.
///
/// The key is the dotted path inside the configuration document, the value is the exact
/// environment variable that feeds it. Only bound names are read from the process environment.
pub type EnvBindings = &'static [(&'static str, &'static str)];

/// Layers an optional `APP_CONFIG` file section under explicit environment variables.
///
/// Precedence is: caller defaults, then the file section, then the bound environment variables.
/// `APP_CONFIG` is optional; an unset variable or a missing file simply skips the file layer.
///
/// App configs read their fields through this type so every process shares the same precedence
/// rules while keeping its own environment variable names.
#[derive(Debug, Clone)]
pub struct ConfigSource {
    figment: Figment,
}

impl ConfigSource {
    /// Builds the source from `APP_CONFIG` and the bound environment variables.
    ///
    /// `section` names the table inside the file that supplies this process's settings.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when the file is unreadable or not valid TOML.
    pub fn from_layers(section: &str, bindings: EnvBindings) -> Result<Self, AppError> {
        let mut figment = Figment::new();
        if let Some(document) = Self::file_document()?
            && let Some(value) = document.find(section)
        {
            figment = figment.merge(Serialized::defaults(value));
        }
        Ok(Self::from_figment(figment.merge(Self::env(bindings))))
    }

    /// Builds the source like [`ConfigSource::from_layers`], ignoring a malformed file.
    ///
    /// Processes whose constructor cannot fail keep reading environment values when the file
    /// cannot be parsed.
    #[must_use]
    pub fn from_layers_lenient(section: &str, bindings: EnvBindings) -> Self {
        match Self::from_layers(section, bindings) {
            Ok(source) => source,
            Err(_) => Self::from_figment(Self::env(bindings)),
        }
    }

    /// Wraps already layered data, used by tests and embedders.
    #[must_use]
    pub fn from_figment(figment: Figment) -> Self {
        Self { figment }
    }

    /// The merged layers.
    #[must_use]
    pub fn figment(&self) -> &Figment {
        &self.figment
    }

    /// Reads a text value, falling back to `default` when the key is absent or not text.
    #[must_use]
    pub fn text(&self, key: &str, default: &str) -> String {
        self.value(key, default.to_owned())
    }

    /// Reads an optional text value.
    #[must_use]
    pub fn optional_text(&self, key: &str) -> Option<String> {
        self.figment
            .extract_inner::<Option<String>>(key)
            .unwrap_or(None)
    }

    /// Reads a required text value.
    ///
    /// # Errors
    ///
    /// Returns a configuration error naming `variable` when the key is absent or not text.
    pub fn required_text(&self, key: &str, variable: &str) -> Result<String, AppError> {
        match self.figment.find_value(key) {
            Ok(value) => value
                .deserialize::<String>()
                .map_err(|_| AppError::Configuration(format!("{variable} must be text"))),
            Err(_) => Err(AppError::Configuration(format!("{variable} is required"))),
        }
    }

    /// Reads a number, falling back to `default` when the key is absent.
    ///
    /// # Errors
    ///
    /// Returns a configuration error naming `variable` when the key is not a number.
    pub fn number<T>(&self, key: &str, variable: &str, default: T) -> Result<T, AppError>
    where
        T: DeserializeOwned,
    {
        match self.figment.find_value(key) {
            Err(_) => Ok(default),
            Ok(_) => self
                .figment
                .extract_inner_lossy::<T>(key)
                .map_err(|_| AppError::Configuration(format!("{variable} must be a number"))),
        }
    }

    /// Reads a value, falling back to `default` when the key is absent or malformed.
    #[must_use]
    pub fn value<T>(&self, key: &str, default: T) -> T
    where
        T: DeserializeOwned,
    {
        self.figment
            .extract_inner_lossy::<T>(key)
            .unwrap_or(default)
    }

    fn env(bindings: EnvBindings) -> Figment {
        let mut figment = Figment::new();
        for (name, value) in Env::raw().iter() {
            if let Some((key, _)) = bindings
                .iter()
                .find(|(_, variable)| variable.eq_ignore_ascii_case(name.as_str()))
            {
                figment = figment.merge(Serialized::default(key, value));
            }
        }
        figment
    }

    fn file_document() -> Result<Option<Value>, AppError> {
        let Some(path) = std::env::var("APP_CONFIG")
            .ok()
            .filter(|value| !value.is_empty())
        else {
            return Ok(None);
        };
        let path = PathBuf::from(path);
        if !path.exists() {
            return Ok(None);
        }
        let document = Figment::from(Toml::file_exact(&path))
            .extract::<Value>()
            .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
        Ok(Some(document))
    }
}

#[cfg(test)]
mod tests {
    use figment::Figment;
    use figment::providers::Serialized;

    use crate::config_source::ConfigSource;

    fn source(layers: Figment) -> ConfigSource {
        ConfigSource::from_figment(layers)
    }

    #[test]
    fn number_falls_back_to_the_default_when_unset() {
        let source = source(Figment::new());
        assert_eq!(
            source
                .number::<u64>("poll_interval_ms", "APP_WEBHOOK_POLL_MS", 7)
                .expect("default"),
            7
        );
    }

    #[test]
    fn number_accepts_a_numeric_string() {
        let source = source(Figment::from(Serialized::default(
            "poll_interval_ms",
            "700",
        )));
        assert_eq!(
            source
                .number::<u64>("poll_interval_ms", "APP_WEBHOOK_POLL_MS", 500)
                .expect("number"),
            700
        );
    }

    #[test]
    fn number_names_the_environment_variable() {
        let source = source(Figment::from(Serialized::default(
            "poll_interval_ms",
            "soon",
        )));
        let error = source
            .number::<u64>("poll_interval_ms", "APP_WEBHOOK_POLL_MS", 7)
            .expect_err("malformed");
        assert!(
            error
                .to_string()
                .contains("APP_WEBHOOK_POLL_MS must be a number")
        );
    }

    #[test]
    fn required_text_reports_the_variable() {
        let source = source(Figment::new());
        let error = source
            .required_text("database_url", "APP_DATABASE_URL")
            .expect_err("missing");
        assert!(error.to_string().contains("APP_DATABASE_URL is required"));
    }

    #[test]
    fn env_value_is_read_as_text() {
        let source = source(Figment::from(Serialized::default(
            "database_url",
            "postgres://db/omni",
        )));
        assert_eq!(
            source
                .required_text("database_url", "APP_DATABASE_URL")
                .expect("value"),
            "postgres://db/omni"
        );
    }
}
