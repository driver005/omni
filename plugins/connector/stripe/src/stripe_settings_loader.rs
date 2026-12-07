use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::stripe_settings::StripeSettings;
use crate::stripe_settings_builder::StripeSettingsBuilder;

/// Loads Stripe settings from defaults, `APP_CONFIG`'s `[stripe]` section, then env vars.
///
/// Environment overrides are `STRIPE_SECRET_KEY`, `STRIPE_BASE_URL`, and `STRIPE_SANDBOX`.
#[derive(Debug, Clone)]
pub struct StripeSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for StripeSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl StripeSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<StripeSettings, AppError> {
        let mut builder = StripeSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(stripe) = file.stripe {
                builder = builder
                    .secret_key(stripe.secret_key)
                    .base_url(stripe.base_url)
                    .sandbox(stripe.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: StripeSettingsBuilder,
    ) -> Result<StripeSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("STRIPE_SECRET_KEY") {
            builder = builder.secret_key(value);
        }
        if let Ok(value) = std::env::var("STRIPE_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("STRIPE_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "STRIPE_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StripeSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(StripeSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!StripeSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(StripeSettingsLoader::parse_bool("sometimes").is_err());
    }
}
