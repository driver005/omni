use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::rapyd_connector::{COUNTRIES, CURRENCIES, DEFAULT_RAPYD_BASE_URL, RapydConnector};

/// Builder for [`RapydConnector`].
///
/// The access key and secret key are required. The base URL defaults to
/// [`DEFAULT_RAPYD_BASE_URL`] and is trimmed of trailing slashes. When no transport is
/// supplied, a [`ReqwestTransport`] with the default timeout is built.
#[derive(Clone)]
pub struct RapydConnectorBuilder {
    access_key: Option<String>,
    secret_key: Option<String>,
    base_url: String,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl RapydConnectorBuilder {
    /// Starts a builder with an access key and secret key.
    #[must_use]
    pub fn new(access_key: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self {
            access_key: Some(access_key.into()),
            secret_key: Some(secret_key.into()),
            base_url: DEFAULT_RAPYD_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<RapydConnector, ConnectorError> {
        let access_key = self
            .access_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_access_key", "Rapyd access key is required", false)
            })?;
        let secret_key = self
            .secret_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_secret_key", "Rapyd secret key is required", false)
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Rapyd base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("rapyd")
            .display_name("Rapyd")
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
        Ok(RapydConnector::assemble(
            manifest, base_url, access_key, secret_key, transport,
        ))
    }
}

impl std::fmt::Debug for RapydConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RapydConnectorBuilder")
            .field("access_key", &"<redacted>")
            .field("secret_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("has_transport", &self.transport.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use connector::ReqwestTransport;

    use super::RapydConnectorBuilder;
    use crate::rapyd_connector::RapydConnector;

    #[test]
    fn rejects_empty_access_key() {
        let error = RapydConnector::builder("", "rapyd_secret")
            .build()
            .expect_err("access key");
        assert_eq!(error.code(), "missing_access_key");
    }

    #[test]
    fn rejects_empty_secret_key() {
        let error = RapydConnector::builder("rapyd_access", "")
            .build()
            .expect_err("secret key");
        assert_eq!(error.code(), "missing_secret_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = RapydConnectorBuilder::new("rapyd_access", "rapyd_secret")
            .base_url("sandboxapi.rapyd.net/v1")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_sandbox_api_root() {
        let connector = RapydConnectorBuilder::new("rapyd_access", "rapyd_secret")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://sandboxapi.rapyd.net/v1");
        assert_eq!(connector.access_key(), "rapyd_access");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = RapydConnectorBuilder::new("rapyd_access", "rapyd_secret")
            .base_url("https://sandboxapi.rapyd.test/v1///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://sandboxapi.rapyd.test/v1");
    }

    #[test]
    fn debug_redacts_both_keys() {
        let builder = RapydConnectorBuilder::new("rapyd_access_secret", "rapyd_secret_key");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("rapyd_access_secret"));
        assert!(!rendered.contains("rapyd_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
