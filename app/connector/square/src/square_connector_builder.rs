use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::square_connector::{COUNTRIES, CURRENCIES, DEFAULT_SQUARE_BASE_URL, SquareConnector};

/// Builder for [`SquareConnector`].
///
/// The access token is required. The base URL defaults to [`DEFAULT_SQUARE_BASE_URL`] and is
/// trimmed of trailing slashes. When no transport is supplied, a [`ReqwestTransport`] with the
/// default timeout is built.
#[derive(Clone)]
pub struct SquareConnectorBuilder {
    access_token: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl SquareConnectorBuilder {
    /// Starts a builder with an access token.
    #[must_use]
    pub fn new(access_token: impl Into<String>) -> Self {
        Self {
            access_token: Some(access_token.into()),
            base_url: DEFAULT_SQUARE_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<SquareConnector, ConnectorError> {
        let access_token = self
            .access_token
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_access_token",
                    "Square access token is required",
                    false,
                )
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Square base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("square")
            .display_name("Square")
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
        Ok(SquareConnector::assemble(
            manifest,
            base_url,
            access_token,
            transport,
        ))
    }
}

impl std::fmt::Debug for SquareConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SquareConnectorBuilder")
            .field("access_token", &"<redacted>")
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

    use super::SquareConnectorBuilder;
    use crate::square_connector::SquareConnector;

    fn transport() -> Arc<ReqwestTransport> {
        Arc::new(ReqwestTransport::new().expect("transport"))
    }

    #[test]
    fn rejects_empty_token() {
        let error = SquareConnector::builder("").build().expect_err("token");
        assert_eq!(error.code(), "missing_access_token");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = SquareConnectorBuilder::new("sq0atp-test")
            .base_url("connect.squareup.com")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_public_api_root() {
        let connector = SquareConnectorBuilder::new("sq0atp-test")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://connect.squareup.com");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = SquareConnectorBuilder::new("sq0atp-test")
            .base_url("https://connect.square.test///")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://connect.square.test");
    }

    #[test]
    fn debug_redacts_the_access_token() {
        let builder = SquareConnectorBuilder::new("sq0atp-secret");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("sq0atp-secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
