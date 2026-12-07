use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::worldpay_connector::{
    COUNTRIES, CURRENCIES, DEFAULT_WORLDPAY_BASE_URL, WorldpayConnector,
};

/// Builder for [`WorldpayConnector`].
///
/// The bearer token and merchant entity are required. The base URL defaults to
/// [`DEFAULT_WORLDPAY_BASE_URL`] and is trimmed of trailing slashes. When no transport is
/// supplied, a [`ReqwestTransport`] with the default timeout is built.
#[derive(Clone)]
pub struct WorldpayConnectorBuilder {
    token: Option<String>,
    base_url: String,
    merchant_id: Option<String>,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl WorldpayConnectorBuilder {
    /// Starts a builder with a bearer token.
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: Some(token.into()),
            base_url: DEFAULT_WORLDPAY_BASE_URL.to_owned(),
            merchant_id: None,
            transport: None,
        }
    }

    /// Overrides the provider base URL.
    #[must_use]
    pub fn base_url(mut self, value: impl Into<String>) -> Self {
        self.base_url = value.into();
        self
    }

    /// Sets the merchant entity sent with each request.
    #[must_use]
    pub fn merchant_id(mut self, value: impl Into<String>) -> Self {
        self.merchant_id = Some(value.into());
        self
    }

    /// Injects an HTTP transport, primarily for tests.
    #[must_use]
    pub fn transport(mut self, value: Arc<dyn HttpTransport>) -> Self {
        self.transport = Some(value);
        self
    }

    /// Validates the configuration and returns the connector.
    pub fn build(self) -> Result<WorldpayConnector, ConnectorError> {
        let token = self
            .token
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_token", "Worldpay bearer token is required", false)
            })?;
        let merchant_id = self
            .merchant_id
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_merchant_id",
                    "Worldpay merchant entity is required",
                    false,
                )
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Worldpay base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("worldpay")
            .display_name("Worldpay")
            .sandbox(true);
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
        Ok(WorldpayConnector::assemble(
            manifest,
            base_url,
            token,
            merchant_id,
            transport,
        ))
    }
}

impl std::fmt::Debug for WorldpayConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorldpayConnectorBuilder")
            .field("token", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("merchant_id", &self.merchant_id)
            .field("has_transport", &self.transport.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use connector::ReqwestTransport;

    use super::WorldpayConnectorBuilder;
    use crate::worldpay_connector::WorldpayConnector;

    #[test]
    fn rejects_empty_token() {
        let error = WorldpayConnector::builder("")
            .merchant_id("MERCHANT_1")
            .build()
            .expect_err("token");
        assert_eq!(error.code(), "missing_token");
    }

    #[test]
    fn rejects_missing_merchant_id() {
        let error = WorldpayConnector::builder("worldpay_token")
            .build()
            .expect_err("merchant");
        assert_eq!(error.code(), "missing_merchant_id");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = WorldpayConnectorBuilder::new("worldpay_token")
            .merchant_id("MERCHANT_1")
            .base_url("try.access.worldpay.com")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_worldpay_api_root() {
        let connector = WorldpayConnectorBuilder::new("worldpay_token")
            .merchant_id("MERCHANT_1")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://try.access.worldpay.com");
        assert_eq!(connector.merchant_id(), "MERCHANT_1");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = WorldpayConnectorBuilder::new("worldpay_token")
            .merchant_id("MERCHANT_1")
            .base_url("https://try.access.worldpay.test///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://try.access.worldpay.test");
    }

    #[test]
    fn debug_redacts_the_token() {
        let builder = WorldpayConnectorBuilder::new("worldpay_secret_token");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("worldpay_secret_token"));
        assert!(rendered.contains("<redacted>"));
    }
}
