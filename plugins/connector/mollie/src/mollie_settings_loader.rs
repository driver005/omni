use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::mollie_settings::MollieSettings;
use crate::mollie_settings_builder::MollieSettingsBuilder;

/// Loads Mollie settings from defaults, `APP_CONFIG`'s `[mollie]` section, then env vars.
///
/// Environment overrides are `MOLLIE_API_KEY` and `MOLLIE_BASE_URL`.
#[derive(Debug, Clone)]
pub struct MollieSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for MollieSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl MollieSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<MollieSettings, AppError> {
        let mut builder = MollieSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(mollie) = file.mollie {
                builder = builder.api_key(mollie.api_key).base_url(mollie.base_url);
            }
        }
        builder = self.apply_env(builder);
        builder.build()
    }

    fn apply_env(&self, mut builder: MollieSettingsBuilder) -> MollieSettingsBuilder {
        if let Ok(value) = std::env::var("MOLLIE_API_KEY") {
            builder = builder.api_key(value);
        }
        if let Ok(value) = std::env::var("MOLLIE_BASE_URL") {
            builder = builder.base_url(value);
        }
        builder
    }
}
