use serde::{Deserialize, Serialize};

use crate::paypal_settings_builder::PayPalSettingsBuilder;

/// PayPal credentials and endpoint selection for the connector worker.
///
/// The client secret and access token are loaded from configuration or environment and are
/// never exposed through `Debug`. No OAuth exchange is performed; the access token must be
/// pre-issued.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PayPalSettings {
    /// PayPal REST application client id.
    pub client_id: String,
    /// PayPal REST application secret.
    pub secret: String,
    /// Pre-issued OAuth access token used as the bearer credential.
    pub access_token: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for PayPalSettings {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            secret: String::new(),
            access_token: String::new(),
            base_url: connector_paypal::DEFAULT_PAYPAL_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl PayPalSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> PayPalSettingsBuilder {
        PayPalSettingsBuilder::new()
    }

    /// Validates credentials and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.client_id.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "PAYPAL_CLIENT_ID is required".to_owned(),
            ));
        }
        if self.secret.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "PAYPAL_SECRET is required".to_owned(),
            ));
        }
        if self.access_token.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "PAYPAL_ACCESS_TOKEN is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "PAYPAL_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for PayPalSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PayPalSettings")
            .field("client_id", &self.client_id)
            .field("secret", &"<redacted>")
            .field("access_token", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::PayPalSettings;

    fn complete() -> PayPalSettings {
        PayPalSettings::builder()
            .client_id("client-id")
            .secret("client-secret")
            .access_token("access-token")
            .build()
            .expect("settings")
    }

    #[test]
    fn rejects_missing_client_id() {
        let error = PayPalSettings::builder()
            .secret("client-secret")
            .access_token("access-token")
            .build()
            .expect_err("client id");
        assert!(error.to_string().contains("PAYPAL_CLIENT_ID"));
    }

    #[test]
    fn rejects_missing_secret() {
        let error = PayPalSettings::builder()
            .client_id("client-id")
            .access_token("access-token")
            .build()
            .expect_err("secret");
        assert!(error.to_string().contains("PAYPAL_SECRET"));
    }

    #[test]
    fn rejects_missing_access_token() {
        let error = PayPalSettings::builder()
            .client_id("client-id")
            .secret("client-secret")
            .build()
            .expect_err("access token");
        assert!(error.to_string().contains("PAYPAL_ACCESS_TOKEN"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = PayPalSettings::builder()
            .client_id("client-id")
            .secret("client-secret")
            .access_token("access-token")
            .base_url("api-m.paypal.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("PAYPAL_BASE_URL"));
    }

    #[test]
    fn debug_redacts_credentials() {
        let rendered = format!("{:?}", complete());
        assert!(!rendered.contains("client-secret"));
        assert!(!rendered.contains("access-token"));
        assert!(rendered.contains("client-id"));
        assert!(rendered.contains("<redacted>"));
    }
}
