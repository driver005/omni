use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::nuvei_connector::{COUNTRIES, CURRENCIES, DEFAULT_NUVEI_BASE_URL, NuveiConnector};

/// Builder for [`NuveiConnector`].
///
/// The merchant id, merchant site id, and secret key are required. The base URL defaults to
/// [`DEFAULT_NUVEI_BASE_URL`] and is trimmed of trailing slashes. When no transport is
/// supplied, a [`ReqwestTransport`] with the default timeout is built.
#[derive(Clone)]
pub struct NuveiConnectorBuilder {
    merchant_id: Option<String>,
    merchant_site_id: Option<String>,
    secret_key: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl NuveiConnectorBuilder {
    /// Starts a builder with the required merchant credentials.
    #[must_use]
    pub fn new(
        merchant_id: impl Into<String>,
        merchant_site_id: impl Into<String>,
        secret_key: impl Into<String>,
    ) -> Self {
        Self {
            merchant_id: Some(merchant_id.into()),
            merchant_site_id: Some(merchant_site_id.into()),
            secret_key: Some(secret_key.into()),
            base_url: DEFAULT_NUVEI_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<NuveiConnector, ConnectorError> {
        let merchant_id = self
            .merchant_id
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_merchant_id",
                    "Nuvei merchant id is required",
                    false,
                )
            })?;
        let merchant_site_id = self
            .merchant_site_id
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_merchant_site_id",
                    "Nuvei merchant site id is required",
                    false,
                )
            })?;
        let secret_key = self
            .secret_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_secret_key", "Nuvei secret key is required", false)
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Nuvei base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("nuvei")
            .display_name("Nuvei")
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
        Ok(NuveiConnector::assemble(
            manifest,
            base_url,
            merchant_id,
            merchant_site_id,
            secret_key,
            transport,
        ))
    }
}

impl std::fmt::Debug for NuveiConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NuveiConnectorBuilder")
            .field("merchant_id", &self.merchant_id)
            .field("merchant_site_id", &self.merchant_site_id)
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

    use super::NuveiConnectorBuilder;
    use crate::nuvei_connector::NuveiConnector;

    #[test]
    fn rejects_empty_merchant_id() {
        let error = NuveiConnector::builder("", "site-1", "secret")
            .build()
            .expect_err("merchant id");
        assert_eq!(error.code(), "missing_merchant_id");
    }

    #[test]
    fn rejects_empty_merchant_site_id() {
        let error = NuveiConnector::builder("merchant-1", "", "secret")
            .build()
            .expect_err("merchant site id");
        assert_eq!(error.code(), "missing_merchant_site_id");
    }

    #[test]
    fn rejects_empty_secret_key() {
        let error = NuveiConnector::builder("merchant-1", "site-1", "")
            .build()
            .expect_err("secret key");
        assert_eq!(error.code(), "missing_secret_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = NuveiConnectorBuilder::new("merchant-1", "site-1", "secret")
            .base_url("ppp-test.nuvei.com/ppp")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_sandbox_api_root() {
        let connector = NuveiConnectorBuilder::new("merchant-1", "site-1", "secret")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://ppp-test.nuvei.com/ppp");
        assert_eq!(connector.merchant_id(), "merchant-1");
        assert_eq!(connector.merchant_site_id(), "site-1");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = NuveiConnectorBuilder::new("merchant-1", "site-1", "secret")
            .base_url("https://ppp-test.nuvei.test///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://ppp-test.nuvei.test");
    }

    #[test]
    fn debug_redacts_the_secret_key() {
        let builder = NuveiConnectorBuilder::new("merchant-1", "site-1", "nuvei_secret_key");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("nuvei_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
