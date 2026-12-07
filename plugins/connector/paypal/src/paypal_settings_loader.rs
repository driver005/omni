use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::paypal_settings::PayPalSettings;
use crate::paypal_settings_builder::PayPalSettingsBuilder;

/// Loads PayPal settings from defaults, `APP_CONFIG`'s `[paypal]` section, then env vars.
///
/// Environment overrides are `PAYPAL_CLIENT_ID`, `PAYPAL_SECRET`, `PAYPAL_ACCESS_TOKEN`, and
/// `PAYPAL_BASE_URL`.
#[derive(Debug, Clone)]
pub struct PayPalSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for PayPalSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl PayPalSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<PayPalSettings, AppError> {
        let mut builder = PayPalSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(paypal) = file.paypal {
                builder = builder
                    .client_id(paypal.client_id)
                    .secret(paypal.secret)
                    .access_token(paypal.access_token)
                    .base_url(paypal.base_url)
                    .sandbox(paypal.sandbox);
            }
        }
        builder = self.apply_env(builder);
        builder.build()
    }

    fn apply_env(&self, mut builder: PayPalSettingsBuilder) -> PayPalSettingsBuilder {
        if let Ok(value) = std::env::var("PAYPAL_CLIENT_ID") {
            builder = builder.client_id(value);
        }
        if let Ok(value) = std::env::var("PAYPAL_SECRET") {
            builder = builder.secret(value);
        }
        if let Ok(value) = std::env::var("PAYPAL_ACCESS_TOKEN") {
            builder = builder.access_token(value);
        }
        if let Ok(value) = std::env::var("PAYPAL_BASE_URL") {
            builder = builder.base_url(value);
        }
        builder
    }
}
