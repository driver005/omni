use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::rapyd_settings::RapydSettings;
use crate::rapyd_settings_builder::RapydSettingsBuilder;

/// Loads Rapyd settings from defaults, `APP_CONFIG`'s `[rapyd]` section, then env vars.
///
/// Environment overrides are `RAPYD_ACCESS_KEY`, `RAPYD_SECRET_KEY`, and `RAPYD_BASE_URL`.
#[derive(Debug, Clone)]
pub struct RapydSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for RapydSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl RapydSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<RapydSettings, AppError> {
        let mut builder = RapydSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(rapyd) = file.rapyd {
                builder = builder
                    .access_key(rapyd.access_key)
                    .secret_key(rapyd.secret_key)
                    .base_url(rapyd.base_url);
            }
        }
        builder = self.apply_env(builder);
        builder.build()
    }

    /// Applies environment variables on top of the file configuration.
    fn apply_env(&self, mut builder: RapydSettingsBuilder) -> RapydSettingsBuilder {
        if let Ok(value) = std::env::var("RAPYD_ACCESS_KEY") {
            builder = builder.access_key(value);
        }
        if let Ok(value) = std::env::var("RAPYD_SECRET_KEY") {
            builder = builder.secret_key(value);
        }
        if let Ok(value) = std::env::var("RAPYD_BASE_URL") {
            builder = builder.base_url(value);
        }
        builder
    }
}
