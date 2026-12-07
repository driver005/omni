use std::sync::Arc;

use connector::{Capability, ConnectorError, ConnectorManifest, HttpTransport, ReqwestTransport};

use crate::paypal_connector::{COUNTRIES, CURRENCIES, DEFAULT_PAYPAL_BASE_URL, PayPalConnector};

/// Builder for [`PayPalConnector`].
///
/// The client id, client secret, and pre-issued access token are required. The base URL
/// defaults to [`DEFAULT_PAYPAL_BASE_URL`] and is trimmed of trailing slashes. When no
/// transport is supplied, a [`ReqwestTransport`] with the default timeout is built.
#[derive(Clone)]
pub struct PayPalConnectorBuilder {
    client_id: String,
    secret: Option<String>,
    access_token: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl PayPalConnectorBuilder {
    /// Starts a builder with the required client id and secret.
    #[must_use]
    pub fn new(client_id: impl Into<String>, secret: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            secret: Some(secret.into()),
            access_token: None,
            base_url: DEFAULT_PAYPAL_BASE_URL.to_owned(),
            sandbox: true,
            transport: None,
        }
    }

    /// Sets the pre-issued OAuth access token.
    #[must_use]
    pub fn access_token(mut self, value: impl Into<String>) -> Self {
        self.access_token = Some(value.into());
        self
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
    pub fn build(self) -> Result<PayPalConnector, ConnectorError> {
        let client_id = self.client_id.trim().to_owned();
        if client_id.is_empty() {
            return Err(ConnectorError::new(
                "missing_client_id",
                "PayPal client id is required",
                false,
            ));
        }
        let secret = self
            .secret
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        if !secret {
            return Err(ConnectorError::new(
                "missing_secret",
                "PayPal client secret is required",
                false,
            ));
        }
        let access_token = self
            .access_token
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_access_token",
                    "PayPal access token is required",
                    false,
                )
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "PayPal base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("paypal")
            .display_name("PayPal")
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
        Ok(PayPalConnector::assemble(
            manifest,
            base_url,
            client_id,
            access_token,
            transport,
        ))
    }
}

impl std::fmt::Debug for PayPalConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PayPalConnectorBuilder")
            .field("client_id", &self.client_id)
            .field("secret", &"<redacted>")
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

    use super::PayPalConnectorBuilder;

    fn transport() -> Arc<ReqwestTransport> {
        Arc::new(ReqwestTransport::new().expect("transport"))
    }

    #[test]
    fn rejects_empty_client_id() {
        let error = PayPalConnectorBuilder::new("", "secret")
            .access_token("token")
            .transport(transport())
            .build()
            .expect_err("client id");
        assert_eq!(error.code(), "missing_client_id");
    }

    #[test]
    fn rejects_empty_secret() {
        let error = PayPalConnectorBuilder::new("client", "")
            .access_token("token")
            .transport(transport())
            .build()
            .expect_err("secret");
        assert_eq!(error.code(), "missing_secret");
    }

    #[test]
    fn rejects_missing_access_token() {
        let error = PayPalConnectorBuilder::new("client", "secret")
            .transport(transport())
            .build()
            .expect_err("token");
        assert_eq!(error.code(), "missing_access_token");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = PayPalConnectorBuilder::new("client", "secret")
            .access_token("token")
            .base_url("api-m.paypal.com")
            .transport(transport())
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_sandbox_root() {
        let connector = PayPalConnectorBuilder::new("client", "secret")
            .access_token("token")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api-m.sandbox.paypal.com");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = PayPalConnectorBuilder::new("client", "secret")
            .access_token("token")
            .base_url("https://api-m.sandbox.test///")
            .transport(transport())
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api-m.sandbox.test");
    }

    #[test]
    fn debug_redacts_credentials() {
        let builder =
            PayPalConnectorBuilder::new("client-id", "client-secret").access_token("access-token");
        let rendered = format!("{builder:?}");
        assert!(!rendered.contains("client-secret"));
        assert!(!rendered.contains("access-token"));
        assert!(rendered.contains("client-id"));
        assert!(rendered.contains("<redacted>"));
    }
}
