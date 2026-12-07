use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;

use crate::core::connector_error::ConnectorError;
use crate::core::http_transport::HttpTransport;

/// Default request timeout for provider calls.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(15);

/// [`HttpTransport`] backed by `reqwest`.
///
/// The timeout applies to the whole request, including connect and body read. A form
/// content type flattens scalar object fields into `application/x-www-form-urlencoded`.
#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    client: reqwest::Client,
    timeout: Duration,
}

impl ReqwestTransport {
    /// Builds a transport with the default 15 second timeout.
    pub fn new() -> Result<Self, ConnectorError> {
        Self::with_timeout(DEFAULT_TIMEOUT)
    }

    /// Builds a transport with an explicit request timeout.
    pub fn with_timeout(timeout: Duration) -> Result<Self, ConnectorError> {
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|error| {
                ConnectorError::new(
                    "transport_build_failed",
                    format!("could not build HTTP client: {error}"),
                    false,
                )
            })?;
        Ok(Self { client, timeout })
    }

    /// Wraps an existing client. The supplied client's timeout is left untouched.
    #[must_use]
    pub fn from_client(client: reqwest::Client) -> Self {
        Self {
            client,
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// Configured request timeout.
    #[must_use]
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    fn is_form(headers: &[(String, String)]) -> bool {
        headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case("content-type")
                && value
                    .to_ascii_lowercase()
                    .starts_with("application/x-www-form-urlencoded")
        })
    }

    fn form_pairs(body: &Value) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(object) = body.as_object() {
            for (key, value) in object {
                match value {
                    Value::String(text) => pairs.push((key.clone(), text.clone())),
                    Value::Number(number) => pairs.push((key.clone(), number.to_string())),
                    Value::Bool(flag) => pairs.push((key.clone(), flag.to_string())),
                    Value::Null | Value::Array(_) | Value::Object(_) => {}
                }
            }
        }
        pairs
    }
}

#[async_trait]
impl HttpTransport for ReqwestTransport {
    async fn post_json(
        &self,
        url: &str,
        headers: &[(String, String)],
        body: Value,
    ) -> Result<(u16, Value), ConnectorError> {
        let mut request = self.client.post(url);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        if Self::is_form(headers) {
            request = request.form(&Self::form_pairs(&body));
        } else {
            request = request.json(&body);
        }
        let response = request
            .send()
            .await
            .map_err(|error| ConnectorError::transport(error.to_string()))?;
        let status = response.status().as_u16();
        let text = response
            .text()
            .await
            .map_err(|error| ConnectorError::transport(error.to_string()))?;
        let parsed = if text.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        };
        Ok((status, parsed))
    }

    async fn get_json(
        &self,
        url: &str,
        headers: &[(String, String)],
    ) -> Result<(u16, Value), ConnectorError> {
        let mut request = self.client.get(url);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let response = request
            .send()
            .await
            .map_err(|error| ConnectorError::transport(error.to_string()))?;
        let status = response.status().as_u16();
        let text = response
            .text()
            .await
            .map_err(|error| ConnectorError::transport(error.to_string()))?;
        let parsed = if text.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        };
        Ok((status, parsed))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::ReqwestTransport;

    #[test]
    fn recognizes_form_content_type_case_insensitively() {
        let headers = vec![(
            "Content-Type".to_owned(),
            "application/x-www-form-urlencoded".to_owned(),
        )];
        assert!(ReqwestTransport::is_form(&headers));
    }

    #[test]
    fn flattens_scalar_form_fields_only() {
        let body = json!({
            "amount": 100,
            "currency": "usd",
            "confirm": true,
            "nested": {"skip": "me"},
            "list": [1, 2],
            "null": null
        });
        let pairs = ReqwestTransport::form_pairs(&body);
        assert!(pairs.contains(&("amount".to_owned(), "100".to_owned())));
        assert!(pairs.contains(&("currency".to_owned(), "usd".to_owned())));
        assert!(pairs.contains(&("confirm".to_owned(), "true".to_owned())));
        assert!(!pairs.iter().any(|(key, _)| key == "nested"));
    }
}
