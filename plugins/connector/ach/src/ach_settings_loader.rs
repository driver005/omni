use std::path::PathBuf;

use errors::AppError;

use crate::ach_settings::AchSettings;
use crate::ach_settings_builder::AchSettingsBuilder;
use crate::app_config_file::AppConfigFile;

/// Loads ACH settings from defaults, `APP_CONFIG`'s `[ach]` section, then env vars.
///
/// Environment overrides are `ACH_API_KEY`, `ACH_BASE_URL`, and `ACH_SANDBOX`.
#[derive(Debug, Clone)]
pub struct AchSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for AchSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl AchSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<AchSettings, AppError> {
        let mut builder = AchSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(ach) = file.ach {
                builder = builder
                    .api_key(ach.api_key)
                    .base_url(ach.base_url)
                    .sandbox(ach.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(&self, mut builder: AchSettingsBuilder) -> Result<AchSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("ACH_API_KEY") {
            builder = builder.api_key(value);
        }
        if let Ok(value) = std::env::var("ACH_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("ACH_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "ACH_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AchSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(AchSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!AchSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(AchSettingsLoader::parse_bool("sometimes").is_err());
    }
}
