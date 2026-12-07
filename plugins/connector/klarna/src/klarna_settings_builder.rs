use connector_klarna::DEFAULT_KLARNA_BASE_URL;
use errors::AppError;

use crate::klarna_settings::KlarnaSettings;

/// Builder for [`KlarnaSettings`].
#[derive(Debug, Default, Clone)]
pub struct KlarnaSettingsBuilder {
    username: Option<String>,
    password: Option<String>,
    base_url: Option<String>,
}

impl KlarnaSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the provider API username.
    #[must_use]
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Sets the provider API password.
    #[must_use]
    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }

    /// Overrides the provider base URL.
    #[must_use]
    pub fn base_url(mut self, value: impl Into<String>) -> Self {
        self.base_url = Some(value.into());
        self
    }

    /// Validates and builds the settings.
    pub fn build(self) -> Result<KlarnaSettings, AppError> {
        let defaults = KlarnaSettings::default();
        let settings = KlarnaSettings {
            username: self.username.unwrap_or(defaults.username),
            password: self.password.unwrap_or(defaults.password),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_KLARNA_BASE_URL.to_owned()),
        };
        settings.validate()?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::KlarnaSettingsBuilder;

    #[test]
    fn trims_the_base_url() {
        let settings = KlarnaSettingsBuilder::new()
            .username("klarna_user")
            .password("klarna_password")
            .base_url("https://api.playground.klarna.test///")
            .build()
            .expect("settings");
        assert_eq!(settings.base_url, "https://api.playground.klarna.test");
    }

    #[test]
    fn defaults_to_the_klarna_playground_root() {
        let settings = KlarnaSettingsBuilder::new()
            .username("klarna_user")
            .password("klarna_password")
            .build()
            .expect("settings");
        assert_eq!(settings.base_url, "https://api.playground.klarna.com");
    }
}
