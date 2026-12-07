use serde::{Deserialize, Serialize};

use crate::sepa_settings_builder::SepaSettingsBuilder;

/// SEPA credentials and endpoint selection for the connector worker.
///
/// The API key is loaded from configuration or `SEPA_API_KEY` and is never exposed through
/// `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SepaSettings {
    /// Gateway API key used as the bearer token.
    pub api_key: String,
    /// Gateway API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for SepaSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: connector_sepa::DEFAULT_SEPA_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl SepaSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> SepaSettingsBuilder {
        SepaSettingsBuilder::new()
    }

    /// Validates the API key and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.api_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "SEPA_API_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "SEPA_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for SepaSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SepaSettings")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::SepaSettings;

    #[test]
    fn rejects_missing_api_key() {
        let error = SepaSettings::default().validate().expect_err("api key");
        assert!(error.to_string().contains("SEPA_API_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = SepaSettings::builder()
            .api_key("sepa-key")
            .base_url("bank-gateway.local")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("SEPA_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let settings = SepaSettings::builder()
            .api_key("sepa-secret-key")
            .build()
            .expect("settings");

        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("sepa-secret-key"));
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("https://bank-gateway.local/sepa"));
    }

    #[test]
    fn sandbox_flag_survives_a_debug_render() {
        let settings = SepaSettings::builder()
            .api_key("sepa-key")
            .sandbox(false)
            .build()
            .expect("settings");

        assert!(!settings.sandbox);
        assert!(format!("{settings:?}").contains("sandbox: false"));
    }
}
