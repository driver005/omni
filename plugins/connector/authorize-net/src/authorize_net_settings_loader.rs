use std::path::PathBuf;

use errors::AppError;

use crate::app_config_file::AppConfigFile;
use crate::authorize_net_settings::AuthorizeNetSettings;
use crate::authorize_net_settings_builder::AuthorizeNetSettingsBuilder;

/// Loads Authorize.net settings from defaults, `APP_CONFIG`, then env vars.
///
/// Environment overrides are `AUTHORIZE_NET_LOGIN_ID`, `AUTHORIZE_NET_TRANSACTION_KEY`,
/// `AUTHORIZE_NET_BASE_URL`, and `AUTHORIZE_NET_SANDBOX`.
#[derive(Debug, Clone)]
pub struct AuthorizeNetSettingsLoader {
    path: Option<PathBuf>,
}

impl Default for AuthorizeNetSettingsLoader {
    fn default() -> Self {
        Self {
            path: std::env::var("APP_CONFIG").ok().map(PathBuf::from),
        }
    }
}

impl AuthorizeNetSettingsLoader {
    /// Creates a loader using `APP_CONFIG`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads, applies env overrides, and validates.
    pub fn load(&self) -> Result<AuthorizeNetSettings, AppError> {
        let mut builder = AuthorizeNetSettings::builder();
        if let Some(path) = self.path.as_ref()
            && path.exists()
        {
            let text = std::fs::read_to_string(path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            let file: AppConfigFile = toml::from_str(&text)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            if let Some(settings) = file.authorize_net {
                builder = builder
                    .api_login_id(settings.api_login_id)
                    .transaction_key(settings.transaction_key)
                    .base_url(settings.base_url)
                    .sandbox(settings.sandbox);
            }
        }
        builder = self.apply_env(builder)?;
        builder.build()
    }

    fn apply_env(
        &self,
        mut builder: AuthorizeNetSettingsBuilder,
    ) -> Result<AuthorizeNetSettingsBuilder, AppError> {
        if let Ok(value) = std::env::var("AUTHORIZE_NET_LOGIN_ID") {
            builder = builder.api_login_id(value);
        }
        if let Ok(value) = std::env::var("AUTHORIZE_NET_TRANSACTION_KEY") {
            builder = builder.transaction_key(value);
        }
        if let Ok(value) = std::env::var("AUTHORIZE_NET_BASE_URL") {
            builder = builder.base_url(value);
        }
        if let Ok(value) = std::env::var("AUTHORIZE_NET_SANDBOX") {
            builder = builder.sandbox(Self::parse_bool(&value)?);
        }
        Ok(builder)
    }

    fn parse_bool(value: &str) -> Result<bool, AppError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => Err(AppError::Configuration(
                "AUTHORIZE_NET_SANDBOX must be true or false".to_owned(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AuthorizeNetSettingsLoader;

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert!(AuthorizeNetSettingsLoader::parse_bool(value).expect("true"));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert!(!AuthorizeNetSettingsLoader::parse_bool(value).expect("false"));
        }
    }

    #[test]
    fn rejects_unknown_boolean() {
        assert!(AuthorizeNetSettingsLoader::parse_bool("sometimes").is_err());
    }
}
