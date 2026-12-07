use connector_adyen::DEFAULT_ADYEN_BASE_URL;
use errors::AppError;

use crate::adyen_settings::AdyenSettings;

/// Builder for [`AdyenSettings`].
#[derive(Debug, Default, Clone)]
pub struct AdyenSettingsBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl AdyenSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the provider API key.
    #[must_use]
    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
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
    pub fn build(self) -> Result<AdyenSettings, AppError> {
        let defaults = AdyenSettings::default();
        let settings = AdyenSettings {
            api_key: self.api_key.unwrap_or(defaults.api_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_ADYEN_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
