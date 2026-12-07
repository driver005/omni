use serde::{Deserialize, Serialize};

use crate::authorize_net_settings_builder::AuthorizeNetSettingsBuilder;

/// Authorize.net credentials and endpoint selection for the connector worker.
///
/// The API login id and transaction key are loaded from configuration or from
/// `AUTHORIZE_NET_LOGIN_ID` and `AUTHORIZE_NET_TRANSACTION_KEY`. The transaction key is never
/// exposed through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthorizeNetSettings {
    /// API login id sent in the Basic credential pair.
    pub api_login_id: String,
    /// Transaction key sent in the Basic credential pair.
    pub transaction_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for AuthorizeNetSettings {
    fn default() -> Self {
        Self {
            api_login_id: String::new(),
            transaction_key: String::new(),
            base_url: connector_authorize_net::DEFAULT_AUTHORIZE_NET_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl AuthorizeNetSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> AuthorizeNetSettingsBuilder {
        AuthorizeNetSettingsBuilder::new()
    }

    /// Validates the credentials and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.api_login_id.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "AUTHORIZE_NET_LOGIN_ID is required".to_owned(),
            ));
        }
        if self.transaction_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "AUTHORIZE_NET_TRANSACTION_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "AUTHORIZE_NET_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for AuthorizeNetSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AuthorizeNetSettings")
            .field("api_login_id", &self.api_login_id)
            .field("transaction_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::AuthorizeNetSettings;

    #[test]
    fn rejects_missing_login_id() {
        let error = AuthorizeNetSettings::default()
            .validate()
            .expect_err("login id");
        assert!(error.to_string().contains("AUTHORIZE_NET_LOGIN_ID"));
    }

    #[test]
    fn rejects_missing_transaction_key() {
        let error = AuthorizeNetSettings::builder()
            .api_login_id("login-1")
            .build()
            .expect_err("transaction key");
        assert!(error.to_string().contains("AUTHORIZE_NET_TRANSACTION_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = AuthorizeNetSettings::builder()
            .api_login_id("login-1")
            .transaction_key("txn-key")
            .base_url("apitest.authorize.net/rest/v1")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("AUTHORIZE_NET_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_transaction_key() {
        let settings = AuthorizeNetSettings::builder()
            .api_login_id("login-1")
            .transaction_key("txn_key_secret")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("txn_key_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
