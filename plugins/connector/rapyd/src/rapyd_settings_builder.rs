use connector_rapyd::DEFAULT_RAPYD_BASE_URL;
use errors::AppError;

use crate::rapyd_settings::RapydSettings;

/// Builder for [`RapydSettings`].
#[derive(Debug, Default, Clone)]
pub struct RapydSettingsBuilder {
    access_key: Option<String>,
    secret_key: Option<String>,
    base_url: Option<String>,
}

impl RapydSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the provider access key.
    #[must_use]
    pub fn access_key(mut self, value: impl Into<String>) -> Self {
        self.access_key = Some(value.into());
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

    /// Validates and builds the settings.
    pub fn build(self) -> Result<RapydSettings, AppError> {
        let defaults = RapydSettings::default();
        let settings = RapydSettings {
            access_key: self.access_key.unwrap_or(defaults.access_key),
            secret_key: self.secret_key.unwrap_or(defaults.secret_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_RAPYD_BASE_URL.to_owned()),
        };
        settings.validate()?;
        Ok(settings)
    }
}
