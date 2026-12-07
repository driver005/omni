use connector_worldpay::DEFAULT_WORLDPAY_BASE_URL;
use errors::AppError;

use crate::worldpay_settings::WorldpaySettings;

/// Builder for [`WorldpaySettings`].
#[derive(Debug, Default, Clone)]
pub struct WorldpaySettingsBuilder {
    token: Option<String>,
    base_url: Option<String>,
    merchant_id: Option<String>,
}

impl WorldpaySettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the provider bearer token.
    #[must_use]
    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Overrides the provider base URL.
    #[must_use]
    pub fn base_url(mut self, value: impl Into<String>) -> Self {
        self.base_url = Some(value.into());
        self
    }

    /// Sets the merchant entity.
    #[must_use]
    pub fn merchant_id(mut self, value: impl Into<String>) -> Self {
        self.merchant_id = Some(value.into());
        self
    }

    /// Validates and builds the settings.
    pub fn build(self) -> Result<WorldpaySettings, AppError> {
        let defaults = WorldpaySettings::default();
        let settings = WorldpaySettings {
            token: self.token.unwrap_or(defaults.token),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_WORLDPAY_BASE_URL.to_owned()),
            merchant_id: self
                .merchant_id
                .map(|value| value.trim().to_owned())
                .unwrap_or(defaults.merchant_id),
        };
        settings.validate()?;
        Ok(settings)
    }
}
