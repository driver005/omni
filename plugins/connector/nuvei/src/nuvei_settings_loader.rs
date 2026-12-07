use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::nuvei_settings::NuveiSettings;
use crate::nuvei_settings_builder::NuveiSettingsBuilder;

/// Loads Nuvei settings from defaults, `APP_CONFIG`, then env vars.
///
/// Environment overrides are `NUVEI_MERCHANT_ID`, `NUVEI_MERCHANT_SITE_ID`,
/// `NUVEI_SECRET_KEY`, `NUVEI_BASE_URL`, and `NUVEI_SANDBOX`.
#[derive(Debug, Clone)]
pub struct NuveiSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for NuveiSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl NuveiSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<NuveiSettings, AppError> {
        let mut builder = NuveiSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(settings) = file.nuvei {
                builder = builder
                    .merchant_id(settings.merchant_id)
                    .merchant_site_id(settings.merchant_site_id)
                    .secret_key(settings.secret_key)
                    .base_url(settings.base_url)
                    .sandbox(settings.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: NuveiSettingsBuilder,
    ) -> Result<NuveiSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("NUVEI_MERCHANT_ID") {
            builder = builder.merchant_id(value);
        }
        if let Ok(value) = std::env::var("NUVEI_MERCHANT_SITE_ID") {
            builder = builder.merchant_site_id(value);
        }
        if let Ok(value) = std::env::var("NUVEI_SECRET_KEY") {
            builder = builder.secret_key(value);
        }
        if let Ok(value) = std::env::var("NUVEI_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("NUVEI_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "NUVEI_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NuveiSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(NuveiSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!NuveiSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(NuveiSettingsLoader::parse_bool("sometimes").is_err());
    }
}
