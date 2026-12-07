use serde::{Deserialize, Serialize};

use crate::adyen_settings_builder::AdyenSettingsBuilder;

/// Adyen credentials and endpoint selection for the connector worker.
///
/// The API key is loaded from configuration, `ADYEN_API_KEY`, or its `ADYEN_SECRET_KEY`
/// alias. It is never exposed through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdyenSettings {
    /// Live or test API key sent in the `x-API-key` header.
    pub api_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for AdyenSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: connector_adyen::DEFAULT_ADYEN_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl AdyenSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> AdyenSettingsBuilder {
        AdyenSettingsBuilder::new()
    }

    /// Validates the API key and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.api_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "ADYEN_API_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "ADYEN_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for AdyenSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AdyenSettings")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::AdyenSettings;

    #[test]
    fn rejects_missing_api_key() {
        let error = AdyenSettings::default().validate().expect_err("api key");
        assert!(error.to_string().contains("ADYEN_API_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = AdyenSettings::builder()
            .api_key("adyen_key")
            .base_url("checkout-test.adyen.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("ADYEN_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let settings = AdyenSettings::builder()
            .api_key("adyen_api_key_secret")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("adyen_api_key_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
