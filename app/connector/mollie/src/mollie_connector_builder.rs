use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::mollie_connector::{COUNTRIES, CURRENCIES, DEFAULT_MOLLIE_BASE_URL, MollieConnector};

/// Builder for [`MollieConnector`].
///
/// The API key is required. The base URL defaults to [`DEFAULT_MOLLIE_BASE_URL`] and is
/// trimmed of trailing slashes. When no transport is supplied, a [`ReqwestTransport`] with
/// the default timeout is built.
#[derive(Clone)]
pub struct MollieConnectorBuilder {
    api_key: Option<String>,
    base_url: String,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl MollieConnectorBuilder {
    /// Starts a builder with an API key.
    #[must_use]
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: Some(api_key.into()),
            base_url: DEFAULT_MOLLIE_BASE_URL.to_owned(),
            transport: None,
        }
    }

    /// Overrides the provider base URL.
    #[must_use]
    pub fn base_url(mut self, value: impl Into<String>) -> Self {
        self.base_url = value.into();
        self
    }

    /// Injects an HTTP transport, primarily for tests.
    #[must_use]
    pub fn transport(mut self, value: Arc<dyn HttpTransport>) -> Self {
        self.transport = Some(value);
        self
    }

    /// Validates the configuration and returns the connector.
    pub fn build(self) -> Result<MollieConnector, ConnectorError> {
        let api_key = self
            .api_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_api_key", "Mollie API key is required", false)
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Mollie base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("mollie")
            .display_name("Mollie")
            .sandbox(false);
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
        Ok(MollieConnector::assemble(
            manifest, base_url, api_key, transport,
        ))
    }
}

impl std::fmt::Debug for MollieConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MollieConnectorBuilder")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("has_transport", &self.transport.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use connector::ReqwestTransport;

    use super::MollieConnectorBuilder;
    use crate::mollie_connector::MollieConnector;

    #[test]
    fn rejects_empty_api_key() {
        let error = MollieConnector::builder("").build().expect_err("api key");
        assert_eq!(error.code(), "missing_api_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = MollieConnectorBuilder::new("mollie_key")
            .base_url("api.mollie.com/v2")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_mollie_api_root() {
        let connector = MollieConnectorBuilder::new("mollie_key")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.mollie.com/v2");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = MollieConnectorBuilder::new("mollie_key")
            .base_url("https://api.mollie.test/v2///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.mollie.test/v2");
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let builder = MollieConnectorBuilder::new("mollie_secret_key");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("mollie_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
