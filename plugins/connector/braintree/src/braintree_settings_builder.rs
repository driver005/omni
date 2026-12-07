use connector_braintree::DEFAULT_BRAINTREE_BASE_URL;
use errors::AppError;

use crate::braintree_settings::BraintreeSettings;

/// Builder for [`BraintreeSettings`].
#[derive(Debug, Default, Clone)]
pub struct BraintreeSettingsBuilder {
    public_key: Option<String>,
    private_key: Option<String>,
    merchant_id: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl BraintreeSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the API public key.
    #[must_use]
    pub fn public_key(mut self, value: impl Into<String>) -> Self {
        self.public_key = Some(value.into());
        self
    }

    /// Sets the API private key.
    #[must_use]
    pub fn private_key(mut self, value: impl Into<String>) -> Self {
        self.private_key = Some(value.into());
        self
    }

    /// Sets the merchant id.
    #[must_use]
    pub fn merchant_id(mut self, value: impl Into<String>) -> Self {
        self.merchant_id = Some(value.into());
        self
    }

    /// Overrides the provider base URL.
    #[must_use]
    pub fn base_url(mut self, value: impl Into<String>) -> Self {
        self.base_url = Some(value.into());
        self
    }

    /// Sets the sandbox flag.
    #[must_use]
    pub fn sandbox(mut self, value: bool) -> Self {
        self.sandbox = Some(value);
        self
    }

    /// Validates and builds the settings.
    pub fn build(self) -> Result<BraintreeSettings, AppError> {
        let defaults = BraintreeSettings::default();
        let settings = BraintreeSettings {
            public_key: self.public_key.unwrap_or(defaults.public_key),
            private_key: self.private_key.unwrap_or(defaults.private_key),
            merchant_id: self.merchant_id.unwrap_or(defaults.merchant_id),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_BRAINTREE_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::BraintreeSettingsBuilder;

    #[test]
    fn trims_the_base_url() {
        let settings = BraintreeSettingsBuilder::new()
            .public_key("public-key")
            .private_key("private-key")
            .merchant_id("merchant-1")
            .base_url("https://api.braintree.test///")
            .build()
            .expect("settings");
        assert_eq!(settings.base_url, "https://api.braintree.test");
    }

    #[test]
    fn defaults_to_the_public_root_and_sandbox_mode() {
        let settings = BraintreeSettingsBuilder::new()
            .public_key("public-key")
            .private_key("private-key")
            .merchant_id("merchant-1")
            .build()
            .expect("settings");
        assert_eq!(settings.base_url, "https://api.braintreegateway.com");
        assert!(settings.sandbox);
    }
}
