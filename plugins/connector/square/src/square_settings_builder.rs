use connector_square::DEFAULT_SQUARE_BASE_URL;
use errors::AppError;

use crate::square_settings::SquareSettings;

/// Builder for [`SquareSettings`].
#[derive(Debug, Default, Clone)]
pub struct SquareSettingsBuilder {
    access_token: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl SquareSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the provider access token.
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
    pub fn build(self) -> Result<SquareSettings, AppError> {
        let defaults = SquareSettings::default();
        let settings = SquareSettings {
            access_token: self.access_token.unwrap_or(defaults.access_token),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_SQUARE_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
