use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::checkout_settings::CheckoutSettings;
use crate::checkout_settings_builder::CheckoutSettingsBuilder;

/// Loads Checkout settings from defaults, `APP_CONFIG`'s `[checkout]` section, then env vars.
///
/// Environment overrides are `CHECKOUT_SECRET_KEY` (alias `CHECKOUT_API_KEY`),
/// `CHECKOUT_BASE_URL`, and `CHECKOUT_SANDBOX`.
#[derive(Debug, Clone)]
pub struct CheckoutSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for CheckoutSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl CheckoutSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<CheckoutSettings, AppError> {
        let mut builder = CheckoutSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(checkout) = file.checkout {
                builder = builder
                    .secret_key(checkout.secret_key)
                    .base_url(checkout.base_url)
                    .sandbox(checkout.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: CheckoutSettingsBuilder,
    ) -> Result<CheckoutSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("CHECKOUT_SECRET_KEY") {
            builder = builder.secret_key(value);
        } else if let Ok(value) = std::env::var("CHECKOUT_API_KEY") {
            builder = builder.secret_key(value);
        }
        if let Ok(value) = std::env::var("CHECKOUT_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("CHECKOUT_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "CHECKOUT_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CheckoutSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(CheckoutSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!CheckoutSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(CheckoutSettingsLoader::parse_bool("sometimes").is_err());
    }
}
