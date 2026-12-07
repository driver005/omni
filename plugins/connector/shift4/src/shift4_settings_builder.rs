use connector_shift4::DEFAULT_SHIFT4_BASE_URL;
use errors::AppError;

use crate::shift4_settings::Shift4Settings;

/// Builder for [`Shift4Settings`].
#[derive(Debug, Default, Clone)]
pub struct Shift4SettingsBuilder {
    secret_key: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl Shift4SettingsBuilder {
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
    pub fn build(self) -> Result<Shift4Settings, AppError> {
        let defaults = Shift4Settings::default();
        let settings = Shift4Settings {
            secret_key: self.secret_key.unwrap_or(defaults.secret_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_SHIFT4_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
