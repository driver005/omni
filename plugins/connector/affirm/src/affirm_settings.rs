use serde::{Deserialize, Serialize};

use crate::affirm_settings_builder::AffirmSettingsBuilder;

/// Affirm credentials and endpoint selection for the connector worker.
///
/// The private key is loaded from configuration or `AFFIRM_PRIVATE_KEY`. It is never exposed
/// through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AffirmSettings {
    /// Public API key sent as the Basic-auth username.
    pub public_key: String,
    /// Private API key sent as the Basic-auth password.
    pub private_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for AffirmSettings {
    fn default() -> Self {
        Self {
            public_key: String::new(),
            private_key: String::new(),
            base_url: connector_affirm::DEFAULT_AFFIRM_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl AffirmSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> AffirmSettingsBuilder {
        AffirmSettingsBuilder::new()
    }

    /// Validates both keys and the endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.public_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "AFFIRM_PUBLIC_KEY is required".to_owned(),
            ));
        }
        if self.private_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "AFFIRM_PRIVATE_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "AFFIRM_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for AffirmSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AffirmSettings")
            .field("public_key", &self.public_key)
            .field("private_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::AffirmSettings;

    #[test]
    fn rejects_missing_public_key() {
        let error = AffirmSettings::builder()
            .private_key("affirm_private")
            .build()
            .expect_err("public key");
        assert!(error.to_string().contains("AFFIRM_PUBLIC_KEY"));
    }

    #[test]
    fn rejects_missing_private_key() {
        let error = AffirmSettings::builder()
            .public_key("affirm_public")
            .build()
            .expect_err("private key");
        assert!(error.to_string().contains("AFFIRM_PRIVATE_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = AffirmSettings::builder()
            .public_key("affirm_public")
            .private_key("affirm_private")
            .base_url("sandbox.affirm.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("AFFIRM_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_private_key() {
        let settings = AffirmSettings::builder()
            .public_key("affirm_public")
            .private_key("affirm_private_secret_key")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("affirm_private_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
