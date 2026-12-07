use connector_affirm::DEFAULT_AFFIRM_BASE_URL;
use errors::AppError;

use crate::affirm_settings::AffirmSettings;

/// Builder for [`AffirmSettings`].
#[derive(Debug, Default, Clone)]
pub struct AffirmSettingsBuilder {
    public_key: Option<String>,
    private_key: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl AffirmSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the provider public key.
    #[must_use]
    pub fn public_key(mut self, value: impl Into<String>) -> Self {
        self.public_key = Some(value.into());
        self
    }

    /// Sets the provider private key.
    #[must_use]
    pub fn private_key(mut self, value: impl Into<String>) -> Self {
        self.private_key = Some(value.into());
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
    pub fn build(self) -> Result<AffirmSettings, AppError> {
        let defaults = AffirmSettings::default();
        let settings = AffirmSettings {
            public_key: self.public_key.unwrap_or(defaults.public_key),
            private_key: self.private_key.unwrap_or(defaults.private_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_AFFIRM_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
