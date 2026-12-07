use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::square_settings::SquareSettings;
use crate::square_settings_builder::SquareSettingsBuilder;

/// Loads Square settings from defaults, `APP_CONFIG`'s `[square]` section, then env vars.
///
/// Environment overrides are `SQUARE_ACCESS_TOKEN`, `SQUARE_BASE_URL`, and `SQUARE_SANDBOX`.
#[derive(Debug, Clone)]
pub struct SquareSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for SquareSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl SquareSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<SquareSettings, AppError> {
        let mut builder = SquareSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(square) = file.square {
                builder = builder
                    .access_token(square.access_token)
                    .base_url(square.base_url)
                    .sandbox(square.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: SquareSettingsBuilder,
    ) -> Result<SquareSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("SQUARE_ACCESS_TOKEN") {
            builder = builder.access_token(value);
        }
        if let Ok(value) = std::env::var("SQUARE_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("SQUARE_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "SQUARE_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SquareSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(SquareSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!SquareSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(SquareSettingsLoader::parse_bool("sometimes").is_err());
    }
}
