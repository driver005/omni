use connector_authorize_net::DEFAULT_AUTHORIZE_NET_BASE_URL;
use errors::AppError;

use crate::authorize_net_settings::AuthorizeNetSettings;

/// Builder for [`AuthorizeNetSettings`].
#[derive(Debug, Default, Clone)]
pub struct AuthorizeNetSettingsBuilder {
    api_login_id: Option<String>,
    transaction_key: Option<String>,
    base_url: Option<String>,
    sandbox: Option<bool>,
}

impl AuthorizeNetSettingsBuilder {
    /// Starts a builder with empty defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the API login id.
    #[must_use]
    pub fn api_login_id(mut self, value: impl Into<String>) -> Self {
        self.api_login_id = Some(value.into());
        self
    }

    /// Sets the transaction key.
    #[must_use]
    pub fn transaction_key(mut self, value: impl Into<String>) -> Self {
        self.transaction_key = Some(value.into());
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
    pub fn build(self) -> Result<AuthorizeNetSettings, AppError> {
        let defaults = AuthorizeNetSettings::default();
        let settings = AuthorizeNetSettings {
            api_login_id: self.api_login_id.unwrap_or(defaults.api_login_id),
            transaction_key: self.transaction_key.unwrap_or(defaults.transaction_key),
            base_url: self
                .base_url
                .map(|value| value.trim().trim_end_matches('/').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_AUTHORIZE_NET_BASE_URL.to_owned()),
            sandbox: self.sandbox.unwrap_or(defaults.sandbox),
        };
        settings.validate()?;
        Ok(settings)
    }
}
