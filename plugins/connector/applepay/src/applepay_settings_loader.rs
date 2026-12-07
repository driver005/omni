use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::applepay_settings::ApplePaySettings;
use crate::applepay_settings_builder::ApplePaySettingsBuilder;

/// Loads Apple Pay settings from defaults, `APP_CONFIG`'s `[applepay]` section, then env vars.
///
/// Environment overrides are `APPLEPAY_MERCHANT_ID`, `APPLEPAY_SECRET_KEY`,
/// `APPLEPAY_BASE_URL`, and `APPLEPAY_SANDBOX`.
#[derive(Debug, Clone)]
pub struct ApplePaySettingsLoader {
    path: Option<PathBuf>,
}

impl Default for ApplePaySettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl ApplePaySettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<ApplePaySettings, AppError> {
        let mut builder = ApplePaySettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(applepay) = file.applepay {
                builder = builder
                    .merchant_id(applepay.merchant_id)
                    .secret_key(applepay.secret_key)
                    .base_url(applepay.base_url)
                    .sandbox(applepay.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: ApplePaySettingsBuilder,
    ) -> Result<ApplePaySettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("APPLEPAY_MERCHANT_ID") {
            builder = builder.merchant_id(value);
        }
        if let Ok(value) = std::env::var("APPLEPAY_SECRET_KEY") {
            builder = builder.secret_key(value);
        }
        if let Ok(value) = std::env::var("APPLEPAY_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("APPLEPAY_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "APPLEPAY_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ApplePaySettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(ApplePaySettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!ApplePaySettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(ApplePaySettingsLoader::parse_bool("sometimes").is_err());
    }
}
