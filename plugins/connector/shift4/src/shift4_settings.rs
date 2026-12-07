use serde::{Deserialize, Serialize};

use crate::shift4_settings_builder::Shift4SettingsBuilder;

/// Shift4 credentials and endpoint selection for the connector worker.
///
/// The secret key is loaded from configuration or `SHIFT4_SECRET_KEY`. It is never exposed
/// through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shift4Settings {
    /// Live or test secret key sent as the bearer token.
    pub secret_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for Shift4Settings {
    fn default() -> Self {
        Self {
            secret_key: String::new(),
            base_url: connector_shift4::DEFAULT_SHIFT4_BASE_URL.to_owned(),
            sandbox: false,
        }
    }
}

impl Shift4Settings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> Shift4SettingsBuilder {
        Shift4SettingsBuilder::new()
    }

    /// Validates the secret key and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.secret_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "SHIFT4_SECRET_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "SHIFT4_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for Shift4Settings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Shift4Settings")
            .field("secret_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::Shift4Settings;

    #[test]
    fn rejects_missing_secret_key() {
        let error = Shift4Settings::default()
            .validate()
            .expect_err("secret key");
        assert!(error.to_string().contains("SHIFT4_SECRET_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = Shift4Settings::builder()
            .secret_key("sk_shift4")
            .base_url("api.shift4.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("SHIFT4_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_secret_key() {
        let settings = Shift4Settings::builder()
            .secret_key("sk_shift4_secret_key")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("sk_shift4_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
