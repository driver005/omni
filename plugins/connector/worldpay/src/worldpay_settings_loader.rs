use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::worldpay_settings::WorldpaySettings;
use crate::worldpay_settings_builder::WorldpaySettingsBuilder;

/// Loads Worldpay settings from defaults, `APP_CONFIG`'s `[worldpay]` section, then env vars.
///
/// Environment overrides are `WORLDPAY_TOKEN`, `WORLDPAY_BASE_URL`, and
/// `WORLDPAY_MERCHANT_ID`.
#[derive(Debug, Clone)]
pub struct WorldpaySettingsLoader {
    path: Option<PathBuf>,
}

impl Default for WorldpaySettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl WorldpaySettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<WorldpaySettings, AppError> {
        let mut builder = WorldpaySettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(worldpay) = file.worldpay {
                builder = builder
                    .token(worldpay.token)
                    .base_url(worldpay.base_url)
                    .merchant_id(worldpay.merchant_id);
            }
        }
        builder = self.apply_env(builder);
        builder.build()
    }

    /// Applies environment variables on top of the file configuration.
    fn apply_env(&self, mut builder: WorldpaySettingsBuilder) -> WorldpaySettingsBuilder {
        if let Ok(value) = std::env::var("WORLDPAY_TOKEN") {
            builder = builder.token(value);
        }
        if let Ok(value) = std::env::var("WORLDPAY_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("WORLDPAY_MERCHANT_ID") {
            builder = builder.merchant_id(value);
        }
        builder
    }
}
