use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::adyen_connector::{
    AdyenConnector, COUNTRIES, CURRENCIES, DEFAULT_ADYEN_BASE_URL, DEFAULT_ADYEN_MERCHANT_ACCOUNT,
};

/// Builder for [`AdyenConnector`].
///
/// The API key is required. The base URL defaults to [`DEFAULT_ADYEN_BASE_URL`] and is
/// trimmed of trailing slashes. When no transport is supplied, a [`ReqwestTransport`] with
/// the default timeout is built.
#[derive(Clone)]
pub struct AdyenConnectorBuilder {
    api_key: Option<String>,
    base_url: String,
    merchant_account: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl AdyenConnectorBuilder {
    /// Starts a builder with an API key.
    #[must_use]
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: Some(api_key.into()),
            base_url: DEFAULT_ADYEN_BASE_URL.to_owned(),
            merchant_account: DEFAULT_ADYEN_MERCHANT_ACCOUNT.to_owned(),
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

    /// Overrides the merchant account sent with each request.
    #[must_use]
    pub fn merchant_account(mut self, value: impl Into<String>) -> Self {
        self.merchant_account = value.into();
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
    pub fn build(self) -> Result<AdyenConnector, ConnectorError> {
        let api_key = self
            .api_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_api_key", "Adyen API key is required", false)
            })?;
        let merchant_account = self.merchant_account.trim();
        if merchant_account.is_empty() {
            return Err(ConnectorError::new(
                "missing_merchant_account",
                "Adyen merchant account is required",
                false,
            ));
        }
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Adyen base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("adyen")
            .display_name("Adyen")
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
        Ok(AdyenConnector::assemble(
            manifest,
            base_url,
            api_key,
            merchant_account.to_owned(),
            transport,
        ))
    }
}

impl std::fmt::Debug for AdyenConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AdyenConnectorBuilder")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("merchant_account", &self.merchant_account)
            .field("sandbox", &self.sandbox)
            .field("has_transport", &self.transport.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use connector::ReqwestTransport;

    use super::AdyenConnectorBuilder;
    use crate::adyen_connector::AdyenConnector;

    #[test]
    fn rejects_empty_api_key() {
        let error = AdyenConnector::builder("").build().expect_err("api key");
        assert_eq!(error.code(), "missing_api_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = AdyenConnectorBuilder::new("adyen_key")
            .base_url("checkout-test.adyen.com")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_sandbox_api_root() {
        let connector = AdyenConnectorBuilder::new("adyen_key")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://checkout-test.adyen.com");
        assert_eq!(connector.merchant_account(), "OmniMerchantAccount");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = AdyenConnectorBuilder::new("adyen_key")
            .base_url("https://checkout-test.adyen.test///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://checkout-test.adyen.test");
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let builder = AdyenConnectorBuilder::new("adyen_secret_key");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("adyen_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
