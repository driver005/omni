use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::checkout_connector::{
    COUNTRIES, CURRENCIES, CheckoutConnector, DEFAULT_CHECKOUT_BASE_URL,
};

/// Builder for [`CheckoutConnector`].
///
/// The secret key is required. The base URL defaults to [`DEFAULT_CHECKOUT_BASE_URL`] and is
/// trimmed of trailing slashes. When no transport is supplied, a [`ReqwestTransport`] with
/// the default timeout is built.
#[derive(Clone)]
pub struct CheckoutConnectorBuilder {
    secret_key: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl CheckoutConnectorBuilder {
    /// Starts a builder with a secret key.
    #[must_use]
    pub fn new(secret_key: impl Into<String>) -> Self {
        Self {
            secret_key: Some(secret_key.into()),
            base_url: DEFAULT_CHECKOUT_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<CheckoutConnector, ConnectorError> {
        let secret_key = self
            .secret_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_secret_key",
                    "Checkout.com secret key is required",
                    false,
                )
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Checkout.com base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("checkout")
            .display_name("Checkout.com")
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
            Capability::Payout,
        ] {
            manifest = manifest.capability(capability);
        }
        let manifest = manifest
            .build()
            .map_err(|error| ConnectorError::new("invalid_manifest", error.to_string(), false))?;
        Ok(CheckoutConnector::assemble(
            manifest, base_url, secret_key, transport,
        ))
    }
}

impl std::fmt::Debug for CheckoutConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CheckoutConnectorBuilder")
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

    use super::CheckoutConnectorBuilder;
    use crate::checkout_connector::CheckoutConnector;

    #[test]
    fn rejects_empty_secret_key() {
        let error = CheckoutConnector::builder("").build().expect_err("secret");
        assert_eq!(error.code(), "missing_secret_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = CheckoutConnectorBuilder::new("cko_key")
            .base_url("api.sandbox.checkout.com")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_sandbox_api_root() {
        let connector = CheckoutConnectorBuilder::new("cko_key")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.sandbox.checkout.com");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = CheckoutConnectorBuilder::new("cko_key")
            .base_url("https://api.sandbox.checkout.test///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.sandbox.checkout.test");
    }

    #[test]
    fn debug_redacts_the_secret_key() {
        let builder = CheckoutConnectorBuilder::new("cko_secret_key");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("cko_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
