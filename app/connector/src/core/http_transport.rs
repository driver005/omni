use async_trait::async_trait;
use serde_json::Value;

use crate::core::connector_error::ConnectorError;

/// Minimal async HTTP surface used by provider connectors.
///
/// Implementations must return the provider status and parsed body even for non-2xx
/// responses so the connector can classify the error. Transport failures map to
/// [`ConnectorError::transport`]. Headers are sent verbatim.
#[async_trait]
pub trait HttpTransport: Send + Sync {
    /// Posts `body` to `url` with `headers` and returns `(status, body)`.
    ///
    /// When the headers select `application/x-www-form-urlencoded`, an object body is
    /// encoded as a flat form instead of JSON.
    async fn post_json(
        &self,
        url: &str,
        headers: &[(String, String)],
        body: Value,
    ) -> Result<(u16, Value), ConnectorError>;

    /// Fetches `url` with `headers` and returns `(status, body)`.
    ///
    /// The default implementation reports the method as unsupported so transports that only
    /// need to post stay simple; the reqwest transport overrides it.
    async fn get_json(
        &self,
        _url: &str,
        _headers: &[(String, String)],
    ) -> Result<(u16, Value), ConnectorError> {
        Err(ConnectorError::unsupported("get_json"))
    }
}
