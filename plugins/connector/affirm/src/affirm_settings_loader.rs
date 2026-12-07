use std::path::PathBuf;

use errors::AppError;

use crate::affirm_settings::AffirmSettings;
use crate::affirm_settings_builder::AffirmSettingsBuilder;
use crate::app_config_file::AppConfigFile;

/// Loads Affirm settings from defaults, `APP_CONFIG`'s `[affirm]` section, then env vars.
///
/// Environment overrides are `AFFIRM_PUBLIC_KEY`, `AFFIRM_PRIVATE_KEY`, `AFFIRM_BASE_URL`,
/// and `AFFIRM_SANDBOX`.
#[derive(Debug, Clone)]
pub struct AffirmSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for AffirmSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl AffirmSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<AffirmSettings, AppError> {
        let mut builder = AffirmSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(affirm) = file.affirm {
                builder = builder
                    .public_key(affirm.public_key)
                    .private_key(affirm.private_key)
                    .base_url(affirm.base_url)
                    .sandbox(affirm.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: AffirmSettingsBuilder,
    ) -> Result<AffirmSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("AFFIRM_PUBLIC_KEY") {
            builder = builder.public_key(value);
        }
        if let Ok(value) = std::env::var("AFFIRM_PRIVATE_KEY") {
            builder = builder.private_key(value);
        }
        if let Ok(value) = std::env::var("AFFIRM_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("AFFIRM_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "AFFIRM_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AffirmSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(AffirmSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!AffirmSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(AffirmSettingsLoader::parse_bool("sometimes").is_err());
    }
}
