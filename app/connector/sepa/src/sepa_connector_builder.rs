use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::sepa_connector::{COUNTRIES, CURRENCIES, DEFAULT_SEPA_BASE_URL, SepaConnector};

/// Builder for [`SepaConnector`].
///
/// The API key is required. The base URL defaults to [`DEFAULT_SEPA_BASE_URL`] and is trimmed
/// of trailing slashes. When no transport is supplied, a [`ReqwestTransport`] with the
/// default timeout is built.
#[derive(Clone)]
pub struct SepaConnectorBuilder {
    api_key: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl SepaConnectorBuilder {
    /// Starts a builder with an API key.
    #[must_use]
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: Some(api_key.into()),
            base_url: DEFAULT_SEPA_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<SepaConnector, ConnectorError> {
        let api_key = self
            .api_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_api_key", "SEPA API key is required", false)
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "SEPA base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("sepa")
            .display_name("SEPA")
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
        Ok(SepaConnector::assemble(
            manifest, base_url, api_key, transport,
        ))
    }
}

impl std::fmt::Debug for SepaConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SepaConnectorBuilder")
            .field("api_key", &"<redacted>")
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

    use super::SepaConnectorBuilder;
    use crate::sepa_connector::SepaConnector;

    fn transport() -> Arc<ReqwestTransport> {
        Arc::new(ReqwestTransport::new().expect("transport"))
    }

    #[test]
    fn rejects_empty_api_key() {
        let error = SepaConnector::builder("").build().expect_err("api key");
        assert_eq!(error.code(), "missing_api_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = SepaConnectorBuilder::new("sepa-key")
            .base_url("bank-gateway.local")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_gateway_root() {
        let connector = SepaConnectorBuilder::new("sepa-key")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://bank-gateway.local/sepa");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = SepaConnectorBuilder::new("sepa-key")
            .base_url("https://bank-gateway.test///")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://bank-gateway.test");
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let builder = SepaConnectorBuilder::new("sepa-secret-key");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("sepa-secret-key"));
        assert!(rendered.contains("<redacted>"));
    }
}
