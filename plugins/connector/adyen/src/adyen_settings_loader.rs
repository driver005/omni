use std::path::PathBuf;

use errors::AppError;

use crate::adyen_settings::AdyenSettings;
use crate::adyen_settings_builder::AdyenSettingsBuilder;
use crate::app_config_file::AppConfigFile;

/// Loads Adyen settings from defaults, `APP_CONFIG`'s `[adyen]` section, then env vars.
///
/// Environment overrides are `ADYEN_API_KEY` (alias `ADYEN_SECRET_KEY`), `ADYEN_BASE_URL`,
/// and `ADYEN_SANDBOX`.
#[derive(Debug, Clone)]
pub struct AdyenSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for AdyenSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl AdyenSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<AdyenSettings, AppError> {
        let mut builder = AdyenSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(adyen) = file.adyen {
                builder = builder
                    .api_key(adyen.api_key)
                    .base_url(adyen.base_url)
                    .sandbox(adyen.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: AdyenSettingsBuilder,
    ) -> Result<AdyenSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("ADYEN_API_KEY") {
            builder = builder.api_key(value);
        } else if let Ok(value) = std::env::var("ADYEN_SECRET_KEY") {
            builder = builder.api_key(value);
        }
        if let Ok(value) = std::env::var("ADYEN_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("ADYEN_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "ADYEN_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AdyenSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(AdyenSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!AdyenSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(AdyenSettingsLoader::parse_bool("sometimes").is_err());
    }
}
