use serde::{Deserialize, Serialize};

use crate::applepay_settings_builder::ApplePaySettingsBuilder;

/// Apple Pay credentials and endpoint selection for the connector worker.
///
/// The merchant id and secret key are loaded from configuration or the `APPLEPAY_*`
/// environment variables. The secret is never exposed through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplePaySettings {
    /// Merchant identifier forwarded to the wallet gateway.
    pub merchant_id: String,
    /// Secret key used as the bearer token.
    pub secret_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for ApplePaySettings {
    fn default() -> Self {
        Self {
            merchant_id: String::new(),
            secret_key: String::new(),
            base_url: connector_applepay::DEFAULT_APPLEPAY_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl ApplePaySettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> ApplePaySettingsBuilder {
        ApplePaySettingsBuilder::new()
    }

    /// Validates the merchant id, secret key, and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.merchant_id.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "APPLEPAY_MERCHANT_ID is required".to_owned(),
            ));
        }
        if self.secret_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "APPLEPAY_SECRET_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "APPLEPAY_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for ApplePaySettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ApplePaySettings")
            .field("merchant_id", &self.merchant_id)
            .field("secret_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::ApplePaySettings;

    #[test]
    fn rejects_missing_merchant_id() {
        let error = ApplePaySettings::builder()
            .secret_key("applepay-test-secret")
            .build()
            .expect_err("merchant id");
        assert!(error.to_string().contains("APPLEPAY_MERCHANT_ID"));
    }

    #[test]
    fn rejects_missing_secret_key() {
        let error = ApplePaySettings::builder()
            .merchant_id("merchant.test")
            .build()
            .expect_err("secret");
        assert!(error.to_string().contains("APPLEPAY_SECRET_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = ApplePaySettings::builder()
            .merchant_id("merchant.test")
            .secret_key("applepay-test-secret")
            .base_url("wallet-gateway.local/applepay")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("APPLEPAY_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_secret_key() {
        let settings = ApplePaySettings::builder()
            .merchant_id("merchant.test")
            .secret_key("applepay-secret-token")
            .build()
            .expect("settings");

        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("applepay-secret-token"));
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("https://wallet-gateway.local/applepay"));
    }

    #[test]
    fn sandbox_flag_survives_a_debug_render() {
        let settings = ApplePaySettings::builder()
            .merchant_id("merchant.test")
            .secret_key("applepay-test-secret")
            .sandbox(false)
            .build()
            .expect("settings");

        assert!(!settings.sandbox);
        assert!(format!("{settings:?}").contains("sandbox: false"));
    }
}
