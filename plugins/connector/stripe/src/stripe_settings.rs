use serde::{Deserialize, Serialize};

use crate::stripe_settings_builder::StripeSettingsBuilder;

/// Stripe credentials and endpoint selection for the connector worker.
///
/// The secret key is loaded from configuration or `STRIPE_SECRET_KEY` and is never exposed
/// through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StripeSettings {
    /// Live or test secret key used as the bearer token.
    pub secret_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for StripeSettings {
    fn default() -> Self {
        Self {
            secret_key: String::new(),
            base_url: connector::DEFAULT_STRIPE_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl StripeSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> StripeSettingsBuilder {
        StripeSettingsBuilder::new()
    }

    /// Validates the secret and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.secret_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "STRIPE_SECRET_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "STRIPE_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for StripeSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StripeSettings")
            .field("secret_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::StripeSettings;

    #[test]
    fn rejects_missing_secret() {
        let error = StripeSettings::default().validate().expect_err("secret");
        assert!(error.to_string().contains("STRIPE_SECRET_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = StripeSettings::builder()
            .secret_key("sk_test")
            .base_url("api.stripe.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("STRIPE_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_secret() {
        let settings = StripeSettings::builder()
            .secret_key("sk_test_secret")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("sk_test_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
