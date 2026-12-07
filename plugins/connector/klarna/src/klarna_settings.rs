use serde::{Deserialize, Serialize};

use crate::klarna_settings_builder::KlarnaSettingsBuilder;

/// Klarna credentials and endpoint selection for the connector worker.
///
/// The password is loaded from configuration or `KLARNA_PASSWORD` and is never exposed through
/// `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KlarnaSettings {
    /// Klarna API username used for Basic authorization.
    pub username: String,
    /// Klarna API password used for Basic authorization.
    pub password: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
}

impl Default for KlarnaSettings {
    fn default() -> Self {
        Self {
            username: String::new(),
            password: String::new(),
            base_url: connector_klarna::DEFAULT_KLARNA_BASE_URL.to_owned(),
        }
    }
}

impl KlarnaSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> KlarnaSettingsBuilder {
        KlarnaSettingsBuilder::new()
    }

    /// Validates credentials and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.username.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "KLARNA_USERNAME is required".to_owned(),
            ));
        }
        if self.password.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "KLARNA_PASSWORD is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "KLARNA_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for KlarnaSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("KlarnaSettings")
            .field("username", &self.username)
            .field("password", &"<redacted>")
            .field("base_url", &self.base_url)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::KlarnaSettings;

    #[test]
    fn rejects_missing_username() {
        let error = KlarnaSettings::builder()
            .password("klarna_password")
            .build()
            .expect_err("username");
        assert!(error.to_string().contains("KLARNA_USERNAME"));
    }

    #[test]
    fn rejects_missing_password() {
        let error = KlarnaSettings::builder()
            .username("klarna_user")
            .build()
            .expect_err("password");
        assert!(error.to_string().contains("KLARNA_PASSWORD"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = KlarnaSettings::builder()
            .username("klarna_user")
            .password("klarna_password")
            .base_url("api.playground.klarna.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("KLARNA_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_password() {
        let settings = KlarnaSettings::builder()
            .username("klarna_user")
            .password("klarna_password_secret")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("klarna_password_secret"));
        assert!(rendered.contains("klarna_user"));
        assert!(rendered.contains("<redacted>"));
    }
}
