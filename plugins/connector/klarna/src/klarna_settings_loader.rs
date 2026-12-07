use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::klarna_settings::KlarnaSettings;
use crate::klarna_settings_builder::KlarnaSettingsBuilder;

/// Loads Klarna settings from defaults, `APP_CONFIG`'s `[klarna]` section, then env vars.
///
/// Environment overrides are `KLARNA_USERNAME`, `KLARNA_PASSWORD`, and `KLARNA_BASE_URL`.
#[derive(Debug, Clone)]
pub struct KlarnaSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for KlarnaSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl KlarnaSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<KlarnaSettings, AppError> {
        let mut builder = KlarnaSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(klarna) = file.klarna {
                builder = builder
                    .username(klarna.username)
                    .password(klarna.password)
                    .base_url(klarna.base_url);
            }
        }
        builder = self.apply_env(builder);
        builder.build()
    }

    fn apply_env(&self, mut builder: KlarnaSettingsBuilder) -> KlarnaSettingsBuilder {
        if let Ok(value) = std::env::var("KLARNA_USERNAME") {
            builder = builder.username(value);
        }
        if let Ok(value) = std::env::var("KLARNA_PASSWORD") {
            builder = builder.password(value);
        }
        if let Ok(value) = std::env::var("KLARNA_BASE_URL") {
            builder = builder.base_url(value);
        }
        builder
    }
}
