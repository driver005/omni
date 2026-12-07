use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::braintree_settings::BraintreeSettings;
use crate::braintree_settings_builder::BraintreeSettingsBuilder;

/// Loads Braintree settings from defaults, `APP_CONFIG`'s `[braintree]` section, then env vars.
///
/// Environment overrides are `BRAINTREE_PUBLIC_KEY`, `BRAINTREE_PRIVATE_KEY`,
/// `BRAINTREE_MERCHANT_ID`, and `BRAINTREE_BASE_URL`.
#[derive(Debug, Clone)]
pub struct BraintreeSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for BraintreeSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl BraintreeSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<BraintreeSettings, AppError> {
        let mut builder = BraintreeSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(braintree) = file.braintree {
                builder = builder
                    .public_key(braintree.public_key)
                    .private_key(braintree.private_key)
                    .merchant_id(braintree.merchant_id)
                    .base_url(braintree.base_url)
                    .sandbox(braintree.sandbox);
            }
        }
        builder = self.apply_env(builder);
        builder.build()
    }

    fn apply_env(&self, mut builder: BraintreeSettingsBuilder) -> BraintreeSettingsBuilder {
        if let Ok(value) = std::env::var("BRAINTREE_PUBLIC_KEY") {
            builder = builder.public_key(value);
        }
        if let Ok(value) = std::env::var("BRAINTREE_PRIVATE_KEY") {
            builder = builder.private_key(value);
        }
        if let Ok(value) = std::env::var("BRAINTREE_MERCHANT_ID") {
            builder = builder.merchant_id(value);
        }
        if let Ok(value) = std::env::var("BRAINTREE_BASE_URL") {
            builder = builder.base_url(value);
        }
        builder
    }
}
