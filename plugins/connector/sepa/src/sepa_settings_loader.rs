use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::sepa_settings::SepaSettings;
use crate::sepa_settings_builder::SepaSettingsBuilder;

/// Loads SEPA settings from defaults, `APP_CONFIG`'s `[sepa]` section, then env vars.
///
/// Environment overrides are `SEPA_API_KEY`, `SEPA_BASE_URL`, and `SEPA_SANDBOX`.
#[derive(Debug, Clone)]
pub struct SepaSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for SepaSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl SepaSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<SepaSettings, AppError> {
        let mut builder = SepaSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(sepa) = file.sepa {
                builder = builder
                    .api_key(sepa.api_key)
                    .base_url(sepa.base_url)
                    .sandbox(sepa.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(&self, mut builder: SepaSettingsBuilder) -> Result<SepaSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("SEPA_API_KEY") {
            builder = builder.api_key(value);
        }
        if let Ok(value) = std::env::var("SEPA_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("SEPA_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "SEPA_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SepaSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(SepaSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!SepaSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(SepaSettingsLoader::parse_bool("sometimes").is_err());
    }
}
