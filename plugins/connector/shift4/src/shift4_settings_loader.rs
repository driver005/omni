use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::shift4_settings::Shift4Settings;
use crate::shift4_settings_builder::Shift4SettingsBuilder;

/// Loads Shift4 settings from defaults, `APP_CONFIG`'s `[shift4]` section, then env vars.
///
/// Environment overrides are `SHIFT4_SECRET_KEY`, `SHIFT4_BASE_URL`, and `SHIFT4_SANDBOX`.
#[derive(Debug, Clone)]
pub struct Shift4SettingsLoader {
    path: Option<PathBuf>,
}

impl Default for Shift4SettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl Shift4SettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<Shift4Settings, AppError> {
        let mut builder = Shift4Settings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(shift4) = file.shift4 {
                builder = builder
                    .secret_key(shift4.secret_key)
                    .base_url(shift4.base_url)
                    .sandbox(shift4.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: Shift4SettingsBuilder,
    ) -> Result<Shift4SettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("SHIFT4_SECRET_KEY") {
            builder = builder.secret_key(value);
        }
        if let Ok(value) = std::env::var("SHIFT4_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("SHIFT4_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "SHIFT4_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Shift4SettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(Shift4SettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!Shift4SettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(Shift4SettingsLoader::parse_bool("sometimes").is_err());
    }
}
