use connector_mollie::DEFAULT_MOLLIE_BASE_URL;
use errors::AppError;

use crate::mollie_settings::MollieSettings;

/// Builder for [`MollieSettings`].
#[derive(Debug, Default, Clone)]
pub struct MollieSettingsBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
}

impl MollieSettingsBuilder {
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

    /// Validates and builds the settings.
    pub fn build(self) -> Result<MollieSettings, AppError> {
        let defaults = MollieSettings::default();
        let settings = MollieSettings {
            api_key: self.api_key.unwrap_or(defaults.api_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_MOLLIE_BASE_URL.to_owned()),
        };
        settings.validate()?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::MollieSettingsBuilder;

    #[test]
    fn trims_the_base_url() {
        let settings = MollieSettingsBuilder::new()
            .api_key("mollie_key")
            .base_url("https://api.mollie.test/v2///")
            .build()
            .expect("settings");
        assert_eq!(settings.base_url, "https://api.mollie.test/v2");
    }

    #[test]
    fn defaults_to_the_mollie_api_root() {
        let settings = MollieSettingsBuilder::new()
            .api_key("mollie_key")
            .build()
            .expect("settings");
        assert_eq!(settings.base_url, "https://api.mollie.com/v2");
    }
}
