use connector_sepa::DEFAULT_SEPA_BASE_URL;
use errors::AppError;

use crate::sepa_settings::SepaSettings;

/// Builder for [`SepaSettings`].
#[derive(Debug, Default, Clone)]
pub struct SepaSettingsBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl SepaSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the gateway API key.
    #[must_use]
    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    /// Overrides the gateway base URL.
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
    pub fn build(self) -> Result<SepaSettings, AppError> {
        let defaults = SepaSettings::default();
        let settings = SepaSettings {
            api_key: self.api_key.unwrap_or(defaults.api_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_SEPA_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
