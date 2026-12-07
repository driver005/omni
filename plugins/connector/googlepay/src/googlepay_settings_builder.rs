use connector_googlepay::DEFAULT_GOOGLEPAY_BASE_URL;
use errors::AppError;

use crate::googlepay_settings::GooglePaySettings;

/// Builder for [`GooglePaySettings`].
#[derive(Debug, Default, Clone)]
pub struct GooglePaySettingsBuilder {
    merchant_id: Option<String>,
    secret_key: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl GooglePaySettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the merchant identifier.
    #[must_use]
    pub fn merchant_id(mut self, value: impl Into<String>) -> Self {
        self.merchant_id = Some(value.into());
        self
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
    pub fn build(self) -> Result<GooglePaySettings, AppError> {
        let defaults = GooglePaySettings::default();
        let settings = GooglePaySettings {
            merchant_id: self.merchant_id.unwrap_or(defaults.merchant_id),
            secret_key: self.secret_key.unwrap_or(defaults.secret_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_GOOGLEPAY_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
