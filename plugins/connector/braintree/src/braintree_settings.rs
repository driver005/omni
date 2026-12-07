use serde::{Deserialize, Serialize};

use crate::braintree_settings_builder::BraintreeSettingsBuilder;

/// Braintree credentials and endpoint selection for the connector worker.
///
/// The private key is loaded from configuration or `BRAINTREE_PRIVATE_KEY` and is never
/// exposed through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BraintreeSettings {
    /// API public key.
    pub public_key: String,
    /// API private key.
    pub private_key: String,
    /// Merchant id sent with authorization requests.
    pub merchant_id: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for BraintreeSettings {
    fn default() -> Self {
        Self {
            public_key: String::new(),
            private_key: String::new(),
            merchant_id: String::new(),
            base_url: connector_braintree::DEFAULT_BRAINTREE_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl BraintreeSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> BraintreeSettingsBuilder {
        BraintreeSettingsBuilder::new()
    }

    /// Validates credentials and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.public_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "BRAINTREE_PUBLIC_KEY is required".to_owned(),
            ));
        }
        if self.private_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "BRAINTREE_PRIVATE_KEY is required".to_owned(),
            ));
        }
        if self.merchant_id.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "BRAINTREE_MERCHANT_ID is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "BRAINTREE_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for BraintreeSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BraintreeSettings")
            .field("public_key", &self.public_key)
            .field("private_key", &"<redacted>")
            .field("merchant_id", &self.merchant_id)
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::BraintreeSettings;

    fn complete() -> BraintreeSettings {
        BraintreeSettings::builder()
            .public_key("public-key")
            .private_key("private-key")
            .merchant_id("merchant-1")
            .build()
            .expect("settings")
    }

    #[test]
    fn rejects_missing_public_key() {
        let error = BraintreeSettings::builder()
            .private_key("private-key")
            .merchant_id("merchant-1")
            .build()
            .expect_err("public key");
        assert!(error.to_string().contains("BRAINTREE_PUBLIC_KEY"));
    }

    #[test]
    fn rejects_missing_private_key() {
        let error = BraintreeSettings::builder()
            .public_key("public-key")
            .merchant_id("merchant-1")
            .build()
            .expect_err("private key");
        assert!(error.to_string().contains("BRAINTREE_PRIVATE_KEY"));
    }

    #[test]
    fn rejects_missing_merchant_id() {
        let error = BraintreeSettings::builder()
            .public_key("public-key")
            .private_key("private-key")
            .build()
            .expect_err("merchant id");
        assert!(error.to_string().contains("BRAINTREE_MERCHANT_ID"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = BraintreeSettings::builder()
            .public_key("public-key")
            .private_key("private-key")
            .merchant_id("merchant-1")
            .base_url("api.braintreegateway.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("BRAINTREE_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_private_key() {
        let rendered = format!("{:?}", complete());
        assert!(!rendered.contains("private-key"));
        assert!(rendered.contains("public-key"));
        assert!(rendered.contains("<redacted>"));
    }
}
