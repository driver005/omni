use connector_paypal::DEFAULT_PAYPAL_BASE_URL;
use errors::AppError;

use crate::paypal_settings::PayPalSettings;

/// Builder for [`PayPalSettings`].
#[derive(Debug, Default, Clone)]
pub struct PayPalSettingsBuilder {
    client_id: Option<String>,
    secret: Option<String>,
    access_token: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl PayPalSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the REST application client id.
    #[must_use]
    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    /// Sets the REST application secret.
    #[must_use]
    pub fn secret(mut self, value: impl Into<String>) -> Self {
        self.secret = Some(value.into());
        self
    }

    /// Sets the pre-issued access token.
    #[must_use]
    pub fn access_token(mut self, value: impl Into<String>) -> Self {
        self.access_token = Some(value.into());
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
    pub fn build(self) -> Result<PayPalSettings, AppError> {
        let defaults = PayPalSettings::default();
        let settings = PayPalSettings {
            client_id: self.client_id.unwrap_or(defaults.client_id),
            secret: self.secret.unwrap_or(defaults.secret),
            access_token: self.access_token.unwrap_or(defaults.access_token),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_PAYPAL_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::PayPalSettingsBuilder;

    #[test]
    fn trims_the_base_url() {
        let settings = PayPalSettingsBuilder::new()
            .client_id("client-id")
            .secret("client-secret")
            .access_token("access-token")
            .base_url("https://api-m.sandbox.paypal.test///")
            .build()
            .expect("settings");
        assert_eq!(settings.base_url, "https://api-m.sandbox.paypal.test");
    }

    #[test]
    fn defaults_to_the_sandbox_root_and_sandbox_mode() {
        let settings = PayPalSettingsBuilder::new()
            .client_id("client-id")
            .secret("client-secret")
            .access_token("access-token")
            .build()
            .expect("settings");
        assert_eq!(settings.base_url, "https://api-m.sandbox.paypal.com");
        assert!(settings.sandbox);
    }
}
