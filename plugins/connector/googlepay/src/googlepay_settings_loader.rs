use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::googlepay_settings::GooglePaySettings;
use crate::googlepay_settings_builder::GooglePaySettingsBuilder;

/// Loads Google Pay settings from defaults, `APP_CONFIG`'s `[googlepay]` section, then env vars.
///
/// Environment overrides are `GOOGLEPAY_MERCHANT_ID`, `GOOGLEPAY_SECRET_KEY`,
/// `GOOGLEPAY_BASE_URL`, and `GOOGLEPAY_SANDBOX`.
#[derive(Debug, Clone)]
pub struct GooglePaySettingsLoader {
    path: Option<PathBuf>,
}

impl Default for GooglePaySettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl GooglePaySettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<GooglePaySettings, AppError> {
        let mut builder = GooglePaySettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(googlepay) = file.googlepay {
                builder = builder
                    .merchant_id(googlepay.merchant_id)
                    .secret_key(googlepay.secret_key)
                    .base_url(googlepay.base_url)
                    .sandbox(googlepay.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: GooglePaySettingsBuilder,
    ) -> Result<GooglePaySettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("GOOGLEPAY_MERCHANT_ID") {
            builder = builder.merchant_id(value);
        }
        if let Ok(value) = std::env::var("GOOGLEPAY_SECRET_KEY") {
            builder = builder.secret_key(value);
        }
        if let Ok(value) = std::env::var("GOOGLEPAY_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("GOOGLEPAY_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "GOOGLEPAY_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GooglePaySettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(GooglePaySettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!GooglePaySettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(GooglePaySettingsLoader::parse_bool("sometimes").is_err());
    }
}
