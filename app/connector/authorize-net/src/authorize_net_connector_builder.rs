use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::authorize_net_connector::{
    AuthorizeNetConnector, COUNTRIES, CURRENCIES, DEFAULT_AUTHORIZE_NET_BASE_URL,
};

/// Builder for [`AuthorizeNetConnector`].
///
/// Both the API login id and the transaction key are required. The base URL defaults to
/// [`DEFAULT_AUTHORIZE_NET_BASE_URL`] and is trimmed of trailing slashes. When no transport is
/// supplied, a [`ReqwestTransport`] with the default timeout is built.
#[derive(Clone)]
pub struct AuthorizeNetConnectorBuilder {
    api_login_id: Option<String>,
    transaction_key: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl AuthorizeNetConnectorBuilder {
    /// Starts a builder with the required credential pair.
    #[must_use]
    pub fn new(api_login_id: impl Into<String>, transaction_key: impl Into<String>) -> Self {
        Self {
            api_login_id: Some(api_login_id.into()),
            transaction_key: Some(transaction_key.into()),
            base_url: DEFAULT_AUTHORIZE_NET_BASE_URL.to_owned(),
            sandbox: true,
            transport: None,
        }
    }

    /// Overrides the provider base URL.
    #[must_use]
    pub fn base_url(mut self, value: impl Into<String>) -> Self {
        self.base_url = value.into();
        self
    }

    /// Sets the sandbox flag exposed by the manifest.
    #[must_use]
    pub fn sandbox(mut self, value: bool) -> Self {
        self.sandbox = value;
        self
    }

    /// Injects an HTTP transport, primarily for tests.
    #[must_use]
    pub fn transport(mut self, value: Arc<dyn HttpTransport>) -> Self {
        self.transport = Some(value);
        self
    }

    /// Validates the configuration and returns the connector.
    pub fn build(self) -> Result<AuthorizeNetConnector, ConnectorError> {
        let api_login_id = self
            .api_login_id
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_login_id",
                    "Authorize.net API login id is required",
                    false,
                )
            })?;
        let transaction_key = self
            .transaction_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_transaction_key",
                    "Authorize.net transaction key is required",
                    false,
                )
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Authorize.net base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("authorize-net")
            .display_name("Authorize.net")
            .sandbox(self.sandbox);
        for currency in CURRENCIES {
            manifest = manifest.currency(*currency);
        }
        for country in COUNTRIES {
            manifest = manifest.country(*country);
        }
        for capability in [
            Capability::Authorize,
            Capability::Capture,
            Capability::Void,
            Capability::Refund,
        ] {
            manifest = manifest.capability(capability);
        }
        let manifest = manifest
            .build()
            .map_err(|error| ConnectorError::new("invalid_manifest", error.to_string(), false))?;
        Ok(AuthorizeNetConnector::assemble(
            manifest,
            base_url,
            api_login_id,
            transaction_key,
            transport,
        ))
    }
}

impl std::fmt::Debug for AuthorizeNetConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AuthorizeNetConnectorBuilder")
            .field("api_login_id", &self.api_login_id)
            .field("transaction_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .field("has_transport", &self.transport.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use connector::ReqwestTransport;

    use super::AuthorizeNetConnectorBuilder;
    use crate::authorize_net_connector::AuthorizeNetConnector;

    #[test]
    fn rejects_empty_login_id() {
        let error = AuthorizeNetConnector::builder("", "txn-key")
            .build()
            .expect_err("login id");
        assert_eq!(error.code(), "missing_login_id");
    }

    #[test]
    fn rejects_empty_transaction_key() {
        let error = AuthorizeNetConnector::builder("login-1", "")
            .build()
            .expect_err("transaction key");
        assert_eq!(error.code(), "missing_transaction_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = AuthorizeNetConnectorBuilder::new("login-1", "txn-key")
            .base_url("apitest.authorize.net/rest/v1")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_sandbox_api_root() {
        let connector = AuthorizeNetConnectorBuilder::new("login-1", "txn-key")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(
            connector.base_url(),
            "https://apitest.authorize.net/rest/v1"
        );
        assert_eq!(connector.api_login_id(), "login-1");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = AuthorizeNetConnectorBuilder::new("login-1", "txn-key")
            .base_url("https://apitest.authorize.test///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://apitest.authorize.test");
    }

    #[test]
    fn debug_redacts_the_transaction_key() {
        let builder = AuthorizeNetConnectorBuilder::new("login-1", "txn_key_secret");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("txn_key_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
