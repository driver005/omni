use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::googlepay_connector::{
    COUNTRIES, CURRENCIES, DEFAULT_GOOGLEPAY_BASE_URL, GooglePayConnector,
};

/// Builder for [`GooglePayConnector`].
///
/// The merchant id and secret key are required. The base URL defaults to
/// [`DEFAULT_GOOGLEPAY_BASE_URL`] and is trimmed of trailing slashes. When no transport is
/// supplied, a [`ReqwestTransport`] with the default timeout is built.
#[derive(Clone)]
pub struct GooglePayConnectorBuilder {
    merchant_id: Option<String>,
    secret_key: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl GooglePayConnectorBuilder {
    /// Starts a builder with a merchant id and secret key.
    #[must_use]
    pub fn new(merchant_id: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self {
            merchant_id: Some(merchant_id.into()),
            secret_key: Some(secret_key.into()),
            base_url: DEFAULT_GOOGLEPAY_BASE_URL.to_owned(),
            sandbox: true,
            transport: None,
        }
    }

    /// Overrides the gateway base URL.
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
    pub fn build(self) -> Result<GooglePayConnector, ConnectorError> {
        let merchant_id = self
            .merchant_id
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_merchant_id",
                    "Google Pay merchant id is required",
                    false,
                )
            })?;
        let secret_key = self
            .secret_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_secret_key",
                    "Google Pay secret key is required",
                    false,
                )
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Google Pay base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("googlepay")
            .display_name("Google Pay")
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
        Ok(GooglePayConnector::assemble(
            manifest,
            merchant_id,
            secret_key,
            base_url,
            transport,
        ))
    }
}

impl std::fmt::Debug for GooglePayConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GooglePayConnectorBuilder")
            .field("merchant_id", &self.merchant_id)
            .field("secret_key", &"<redacted>")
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

    use super::GooglePayConnectorBuilder;
    use crate::googlepay_connector::{DEFAULT_GOOGLEPAY_BASE_URL, GooglePayConnector};

    fn transport() -> Arc<ReqwestTransport> {
        Arc::new(ReqwestTransport::new().expect("transport"))
    }

    #[test]
    fn rejects_empty_merchant_id() {
        let error = GooglePayConnector::builder("", "secret")
            .build()
            .expect_err("merchant id");
        assert_eq!(error.code(), "missing_merchant_id");
    }

    #[test]
    fn rejects_empty_secret_key() {
        let error = GooglePayConnector::builder("merchant.test", "")
            .build()
            .expect_err("secret");
        assert_eq!(error.code(), "missing_secret_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = GooglePayConnectorBuilder::new("merchant.test", "secret")
            .base_url("wallet-gateway.local/googlepay")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_wallet_gateway_root() {
        let connector = GooglePayConnectorBuilder::new("merchant.test", "secret")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), DEFAULT_GOOGLEPAY_BASE_URL);
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = GooglePayConnectorBuilder::new("merchant.test", "secret")
            .base_url("https://wallet.test/googlepay///")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://wallet.test/googlepay");
    }

    #[test]
    fn debug_redacts_the_secret_key() {
        let builder = GooglePayConnectorBuilder::new("merchant.test", "googlepay-secret");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("googlepay-secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
