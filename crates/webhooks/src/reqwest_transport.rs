use errors::{AppError, ErrorKind};

use crate::{HttpRequest, HttpResponse, HttpTransport};

/// `reqwest`-backed [`HttpTransport`].
///
/// Owns one pooled client so connections are reused across deliveries. The per-attempt
/// timeout travels with each request. Request bodies are never logged.
#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    client: reqwest::Client,
}

impl ReqwestTransport {
    /// Builds the shared HTTP client.
    pub fn new() -> Result<Self, AppError> {
        let client = reqwest::Client::builder()
            .build()
            .map_err(|error| AppError::internal(format!("webhook http client: {error}")))?;
        Ok(Self { client })
    }

    /// Wraps an already configured client.
    #[must_use]
    pub fn from_client(client: reqwest::Client) -> Self {
        Self { client }
    }
}

#[async_trait::async_trait]
impl HttpTransport for ReqwestTransport {
    async fn post(&self, request: HttpRequest) -> Result<HttpResponse, AppError> {
        let mut builder = self
            .client
            .post(request.url())
            .timeout(request.timeout())
            .body(request.body().to_vec());
        for (name, value) in request.headers() {
            builder = builder.header(name.as_str(), value.as_str());
        }
        let response = builder.send().await.map_err(|_| {
            AppError::request(ErrorKind::Unavailable, "merchant webhook transport error")
        })?;
        Ok(HttpResponse::new(response.status().as_u16()))
    }
}
