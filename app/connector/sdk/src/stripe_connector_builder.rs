use std::sync::Arc;

use crate::capability::Capability;
use crate::connector_error::ConnectorError;
use crate::connector_manifest::ConnectorManifest;
use crate::http_transport::HttpTransport;
use crate::reqwest_transport::ReqwestTransport;
use crate::stripe_connector::{COUNTRIES, CURRENCIES, DEFAULT_STRIPE_BASE_URL, StripeConnector};

/// Builder for [`StripeConnector`].
///
/// The secret key is required. The base URL defaults to
/// [`DEFAULT_STRIPE_BASE_URL`] and trimmed of trailing slashes. When no transport is
/// supplied, a [`ReqwestTransport`] with the default timeout is built.
#[derive(Clone)]
pub struct StripeConnectorBuilder {
    secret_key: Option<String>,
    base_url: String,
    sandbox: bool,
    transport: Option<Arc<dyn HttpTransport>>,
}

impl StripeConnectorBuilder {
    /// Starts a builder with a secret key.
    #[must_use]
    pub fn new(secret_key: impl Into<String>) -> Self {
        Self {
            secret_key: Some(secret_key.into()),
            base_url: DEFAULT_STRIPE_BASE_URL.to_owned(),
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
    pub fn build(self) -> Result<StripeConnector, ConnectorError> {
        let secret_key = self
            .secret_key
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new("missing_secret_key", "Stripe secret key is required", false)
            })?;
        let base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        if base_url.is_empty()
            || !(base_url.starts_with("https://") || base_url.starts_with("http://"))
        {
            return Err(ConnectorError::new(
                "invalid_base_url",
                "Stripe base URL must start with http:// or https://",
                false,
            ));
        }
        let transport = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };
        let mut manifest = ConnectorManifest::builder()
            .id("stripe")
            .display_name("Stripe")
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
        Ok(StripeConnector::assemble(
            manifest, base_url, secret_key, transport,
        ))
    }
}

impl std::fmt::Debug for StripeConnectorBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StripeConnectorBuilder")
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

    use super::StripeConnectorBuilder;
    use crate::reqwest_transport::ReqwestTransport;
    use crate::stripe_connector::StripeConnector;

    #[test]
    fn rejects_empty_secret() {
        let error = StripeConnector::builder("").build().expect_err("secret");
        assert_eq!(error.code(), "missing_secret_key");
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = StripeConnectorBuilder::new("sk_test")
            .base_url("api.stripe.com")
            .build()
            .expect_err("base url");
        assert_eq!(error.code(), "invalid_base_url");
    }

    #[test]
    fn defaults_to_the_public_api_root() {
        let connector = StripeConnectorBuilder::new("sk_test")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.stripe.com");
    }

    #[test]
    fn trims_trailing_slashes() {
        let connector = StripeConnectorBuilder::new("sk_test")
            .base_url("https://api.stripe.test///")
            .transport(Arc::new(ReqwestTransport::new().expect("transport")))
            .build()
            .expect("connector");
        assert_eq!(connector.base_url(), "https://api.stripe.test");
    }
}
