use std::sync::Arc;

use base64::Engine;
use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::braintree_connector::{
    BraintreeConnector, COUNTRIES, CURRENCIES, DEFAULT_BRAINTREE_BASE_URL,
};

/// Builder for [`BraintreeConnector`].
///
/// Public key, private key, and merchant id are required. The base URL defaults to
/// [`DEFAULT_BRAINTREE_BASE_URL`] and is trimmed of trailing slashes. Basic authorization is
/// derived once from the key pair. When no transport is supplied, a [`ReqwestTransport`] with
/// the default timeout is built.
#[derive(Clone)]
pub struct BraintreeConnectorBuilder {
    public_key: Option<String>,
    private_key: Option<String>,
    merchant_id: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl BraintreeConnectorBuilder {
    /// Starts a builder with the required API credentials.
    #[must_use]
    pub fn new(
        public_key: impl Into<String>,
        private_key: impl Into<String>,
        merchant_id: impl Into<String>,
    ) -> Self {
        Self {
            public_key: Some(public_key.into()),
            private_key: Some(private_key.into()),
            merchant_id: Some(merchant_id.into()),
            base_url: DEFAULT_BRAINTREE_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<BraintreeConnector, ConnectorError> {
        let public_key = self
            .public_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_public_key",
                    "Braintree public key is required",
                    false,
                )
            })?;
        let private_key = self
            .private_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_private_key",
                    "Braintree private key is required",
                    false,
                )
            })?;
        let merchant_id = self
            .merchant_id
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_merchant_id",
                    "Braintree merchant id is required",
                    false,
                )
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Braintree base URL must start with http:// or https://",
                false,
            ));
        }
        let authorization =
            base64::engine::general_purpose::STANDARD.encode(format!("{public_key}:{private_key}"));
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("braintree")
            .display_name("Braintree")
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
        Ok(BraintreeConnector::assemble(
            manifest,
            base_url,
            public_key,
            merchant_id,
            authorization,
            transport,
        ))
    }
}

impl std::fmt::Debug for BraintreeConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BraintreeConnectorBuilder")
            .field("public_key", &self.public_key)
            .field("private_key", &"<redacted>")
            .field("merchant_id", &self.merchant_id)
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

    use super::BraintreeConnectorBuilder;

    fn transport() -> Arc<ReqwestTransport> {
        Arc::new(ReqwestTransport::new().expect("transport"))
    }

    #[test]
    fn rejects_empty_public_key() {
        let error = BraintreeConnectorBuilder::new("", "private", "merchant")
            .transport(transport())
            .build()
            .expect_err("public key");
        assert_eq!(error.code(), "missing_public_key");
    }

    #[test]
    fn rejects_empty_private_key() {
        let error = BraintreeConnectorBuilder::new("public", "", "merchant")
            .transport(transport())
            .build()
            .expect_err("private key");
        assert_eq!(error.code(), "missing_private_key");
    }

    #[test]
    fn rejects_empty_merchant_id() {
        let error = BraintreeConnectorBuilder::new("public", "private", "")
            .transport(transport())
            .build()
            .expect_err("merchant id");
        assert_eq!(error.code(), "missing_merchant_id");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = BraintreeConnectorBuilder::new("public", "private", "merchant")
            .base_url("api.braintreegateway.com")
            .transport(transport())
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_public_api_root() {
        let connector = BraintreeConnectorBuilder::new("public", "private", "merchant")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.braintreegateway.com");
        assert_eq!(connector.merchant_id(), "merchant");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = BraintreeConnectorBuilder::new("public", "private", "merchant")
            .base_url("https://api.braintree.test///")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.braintree.test");
    }

    #[test]
    fn debug_redacts_the_private_key() {
        let builder = BraintreeConnectorBuilder::new("public-key", "private-key", "merchant");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("private-key"));
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("public-key"));
    }
}
