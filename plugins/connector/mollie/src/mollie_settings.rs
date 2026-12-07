use serde::{Deserialize, Serialize};

use crate::mollie_settings_builder::MollieSettingsBuilder;

/// Mollie credentials and endpoint selection for the connector worker.
///
/// The API key is loaded from configuration or `MOLLIE_API_KEY` and is never exposed through
/// `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MollieSettings {
    /// Mollie API key sent in the `Authorization` header.
    pub api_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
}

impl Default for MollieSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: connector_mollie::DEFAULT_MOLLIE_BASE_URL.to_owned(),
        }
    }
}

impl MollieSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> MollieSettingsBuilder {
        MollieSettingsBuilder::new()
    }

    /// Validates the API key and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.api_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "MOLLIE_API_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "MOLLIE_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for MollieSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MollieSettings")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::MollieSettings;

    #[test]
    fn rejects_missing_api_key() {
        let error = MollieSettings::default().validate().expect_err("api key");
        assert!(error.to_string().contains("MOLLIE_API_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = MollieSettings::builder()
            .api_key("mollie_key")
            .base_url("api.mollie.com/v2")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("MOLLIE_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let settings = MollieSettings::builder()
            .api_key("mollie_api_key_secret")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("mollie_api_key_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
