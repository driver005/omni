use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::klarna_connector::{COUNTRIES, CURRENCIES, DEFAULT_KLARNA_BASE_URL, KlarnaConnector};

/// Builder for [`KlarnaConnector`].
///
/// The username and password are required. The base URL defaults to
/// [`DEFAULT_KLARNA_BASE_URL`] and is trimmed of trailing slashes. When no transport is
/// supplied, a [`ReqwestTransport`] with the default timeout is built.
#[derive(Clone)]
pub struct KlarnaConnectorBuilder {
    username: Option<String>,
    password: Option<String>,
    base_url: String,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl KlarnaConnectorBuilder {
    /// Starts a builder with API credentials.
    #[must_use]
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: Some(username.into()),
            password: Some(password.into()),
            base_url: DEFAULT_KLARNA_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<KlarnaConnector, ConnectorError> {
        let username = self
            .username
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_username", "Klarna username is required", false)
            })?;
        let password = self
            .password
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_password", "Klarna password is required", false)
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Klarna base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let sandbox = base_url.contains("playground") || base_url.contains("sandbox");
        let authorization = KlarnaConnector::basic_authorization(&username, &password);
        let mut manifest = ConnectorManifest::builder()
            .id("klarna")
            .display_name("Klarna")
            .sandbox(sandbox);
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
            Capability::Dispute,
        ] {
            manifest = manifest.capability(capability);
        }
        let manifest = manifest
            .build()
            .map_err(|error| ConnectorError::new("invalid_manifest", error.to_string(), false))?;
        Ok(KlarnaConnector::assemble(
            manifest,
            base_url,
            username,
            authorization,
            transport,
        ))
    }
}

impl std::fmt::Debug for KlarnaConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("KlarnaConnectorBuilder")
            .field("username", &self.username)
            .field("password", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("has_transport", &self.transport.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use connector::{Connector, ReqwestTransport};

    use super::KlarnaConnectorBuilder;

    fn transport() -> Arc<ReqwestTransport> {
        Arc::new(ReqwestTransport::new().expect("transport"))
    }

    #[test]
    fn rejects_empty_username() {
        let error = KlarnaConnectorBuilder::new("", "password")
            .transport(transport())
            .build()
            .expect_err("username");
        assert_eq!(error.code(), "missing_username");
    }

    #[test]
    fn rejects_empty_password() {
        let error = KlarnaConnectorBuilder::new("username", "")
            .transport(transport())
            .build()
            .expect_err("password");
        assert_eq!(error.code(), "missing_password");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = KlarnaConnectorBuilder::new("username", "password")
            .base_url("api.playground.klarna.com")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_klarna_playground_root() {
        let connector = KlarnaConnectorBuilder::new("username", "password")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.playground.klarna.com");
        assert_eq!(connector.username(), "username");
        assert!(connector.manifest().sandbox());
    }

    #[test]
    fn trims_trailing_slashes_and_marks_production_live() {
        let connector = KlarnaConnectorBuilder::new("username", "password")
            .base_url("https://api.klarna.test///")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.klarna.test");
        assert!(!connector.manifest().sandbox());
    }

    #[test]
    fn debug_redacts_the_password() {
        let builder = KlarnaConnectorBuilder::new("username", "klarna_secret_password");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("klarna_secret_password"));
        assert!(rendered.contains("<redacted>"));
    }
}
