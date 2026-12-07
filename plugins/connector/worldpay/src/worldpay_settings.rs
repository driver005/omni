use serde::{Deserialize, Serialize};

use crate::worldpay_settings_builder::WorldpaySettingsBuilder;

/// Worldpay credentials and endpoint selection for the connector worker.
///
/// The bearer token is loaded from configuration or `WORLDPAY_TOKEN` and is never exposed
/// through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldpaySettings {
    /// Bearer token sent in the `Authorization` header.
    pub token: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Merchant entity sent with each request.
    pub merchant_id: String,
}

impl Default for WorldpaySettings {
    fn default() -> Self {
        Self {
            token: String::new(),
            base_url: connector_worldpay::DEFAULT_WORLDPAY_BASE_URL.to_owned(),
            merchant_id: String::new(),
        }
    }
}

impl WorldpaySettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> WorldpaySettingsBuilder {
        WorldpaySettingsBuilder::new()
    }

    /// Validates the token, base URL, and merchant entity.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.token.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "WORLDPAY_TOKEN is required".to_owned(),
            ));
        }
        if self.merchant_id.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "WORLDPAY_MERCHANT_ID is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "WORLDPAY_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for WorldpaySettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorldpaySettings")
            .field("token", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("merchant_id", &self.merchant_id)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::WorldpaySettings;

    #[test]
    fn rejects_missing_token() {
        let error = WorldpaySettings::default().validate().expect_err("token");
        assert!(error.to_string().contains("WORLDPAY_TOKEN"));
    }

    #[test]
    fn rejects_missing_merchant_id() {
        let error = WorldpaySettings::builder()
            .token("worldpay_token")
            .build()
            .expect_err("merchant");
        assert!(error.to_string().contains("WORLDPAY_MERCHANT_ID"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = WorldpaySettings::builder()
            .token("worldpay_token")
            .merchant_id("MERCHANT_1")
            .base_url("try.access.worldpay.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("WORLDPAY_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_token() {
        let settings = WorldpaySettings::builder()
            .token("worldpay_token_secret")
            .merchant_id("MERCHANT_1")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("worldpay_token_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
