use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::affirm_connector::{AffirmConnector, COUNTRIES, CURRENCIES, DEFAULT_AFFIRM_BASE_URL};

/// Builder for [`AffirmConnector`].
///
/// Both keys are required. The base URL defaults to [`DEFAULT_AFFIRM_BASE_URL`] and is
/// trimmed of trailing slashes. When no transport is supplied, a [`ReqwestTransport`] with
/// the default timeout is built.
#[derive(Clone)]
pub struct AffirmConnectorBuilder {
    public_key: Option<String>,
    private_key: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl AffirmConnectorBuilder {
    /// Starts a builder with the required public and private keys.
    #[must_use]
    pub fn new(public_key: impl Into<String>, private_key: impl Into<String>) -> Self {
        Self {
            public_key: Some(public_key.into()),
            private_key: Some(private_key.into()),
            base_url: DEFAULT_AFFIRM_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<AffirmConnector, ConnectorError> {
        let public_key = self
            .public_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_public_key", "Affirm public key is required", false)
            })?;
        let private_key = self
            .private_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_private_key",
                    "Affirm private key is required",
                    false,
                )
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Affirm base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("affirm")
            .display_name("Affirm")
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
        Ok(AffirmConnector::assemble(
            manifest,
            base_url,
            public_key,
            private_key,
            transport,
        ))
    }
}

impl std::fmt::Debug for AffirmConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AffirmConnectorBuilder")
            .field("public_key", &self.public_key)
            .field("private_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .field("has_transport", &self.transport.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use connector::{Connector, ReqwestTransport};

    use super::AffirmConnectorBuilder;
    use crate::affirm_connector::AffirmConnector;

    #[test]
    fn rejects_empty_public_key() {
        let error = AffirmConnector::builder("", "affirm_private")
            .build()
            .expect_err("public key");
        assert_eq!(error.code(), "missing_public_key");
    }

    #[test]
    fn rejects_empty_private_key() {
        let error = AffirmConnector::builder("affirm_public", "")
            .build()
            .expect_err("private key");
        assert_eq!(error.code(), "missing_private_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = AffirmConnectorBuilder::new("affirm_public", "affirm_private")
            .base_url("sandbox.affirm.com")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_sandbox_api_root() {
        let connector = AffirmConnectorBuilder::new("affirm_public", "affirm_private")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://sandbox.affirm.com/api/v1");
        assert!(connector.manifest().sandbox());
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = AffirmConnectorBuilder::new("affirm_public", "affirm_private")
            .base_url("https://sandbox.affirm.test/api/v1///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://sandbox.affirm.test/api/v1");
    }

    #[test]
    fn debug_redacts_the_private_key() {
        let builder = AffirmConnectorBuilder::new("affirm_public", "affirm_private_secret_key");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("affirm_private_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
