use serde::{Deserialize, Serialize};

use crate::checkout_settings_builder::CheckoutSettingsBuilder;

/// Checkout credentials and endpoint selection for the connector worker.
///
/// The secret key is loaded from configuration or `CHECKOUT_SECRET_KEY` and is never exposed
/// through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckoutSettings {
    /// Live or test secret key used as the bearer token.
    pub secret_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for CheckoutSettings {
    fn default() -> Self {
        Self {
            secret_key: String::new(),
            base_url: connector_checkout::DEFAULT_CHECKOUT_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl CheckoutSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> CheckoutSettingsBuilder {
        CheckoutSettingsBuilder::new()
    }

    /// Validates the secret and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.secret_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "CHECKOUT_SECRET_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "CHECKOUT_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for CheckoutSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CheckoutSettings")
            .field("secret_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::CheckoutSettings;

    #[test]
    fn rejects_missing_secret() {
        let error = CheckoutSettings::default().validate().expect_err("secret");
        assert!(error.to_string().contains("CHECKOUT_SECRET_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = CheckoutSettings::builder()
            .secret_key("sk_test")
            .base_url("api.checkout.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("CHECKOUT_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_secret() {
        let settings = CheckoutSettings::builder()
            .secret_key("sk_test_secret")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("sk_test_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
