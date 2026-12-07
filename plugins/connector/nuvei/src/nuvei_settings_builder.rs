use connector_nuvei::DEFAULT_NUVEI_BASE_URL;
use errors::AppError;

use crate::nuvei_settings::NuveiSettings;

/// Builder for [`NuveiSettings`].
#[derive(Debug, Default, Clone)]
pub struct NuveiSettingsBuilder {
    merchant_id: Option<String>,
    merchant_site_id: Option<String>,
    secret_key: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl NuveiSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the merchant id.
    #[must_use]
    pub fn merchant_id(mut self, value: impl Into<String>) -> Self {
        self.merchant_id = Some(value.into());
        self
    }

    /// Sets the merchant site id.
    #[must_use]
    pub fn merchant_site_id(mut self, value: impl Into<String>) -> Self {
        self.merchant_site_id = Some(value.into());
        self
    }

    /// Sets the secret key.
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
    pub fn build(self) -> Result<NuveiSettings, AppError> {
        let defaults = NuveiSettings::default();
        let settings = NuveiSettings {
            merchant_id: self.merchant_id.unwrap_or(defaults.merchant_id),
            merchant_site_id: self.merchant_site_id.unwrap_or(defaults.merchant_site_id),
            secret_key: self.secret_key.unwrap_or(defaults.secret_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_NUVEI_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
