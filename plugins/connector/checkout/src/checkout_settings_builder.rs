use connector_checkout::DEFAULT_CHECKOUT_BASE_URL;
use errors::AppError;

use crate::checkout_settings::CheckoutSettings;

/// Builder for [`CheckoutSettings`].
#[derive(Debug, Default, Clone)]
pub struct CheckoutSettingsBuilder {
    secret_key: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl CheckoutSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the provider secret key.
    #[must_use]
    pub fn secret_key(mut self, value: impl Into<String>) -> Self {
        self.secret_key = Some(value.into());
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
    pub fn build(self) -> Result<CheckoutSettings, AppError> {
        let defaults = CheckoutSettings::default();
        let settings = CheckoutSettings {
            secret_key: self.secret_key.unwrap_or(defaults.secret_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_CHECKOUT_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
