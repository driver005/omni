use std::time::Duration;

/// One outbound HTTP request handed to an [`HttpTransport`].
///
/// The body is carried as bytes so a transport never parses or logs it. Callers build
/// requests exclusively through [`crate::MerchantWebhookClient`]. `Debug` prints header
/// names and the body length only, so an accidental debug log cannot leak a body or a
/// signature.
#[derive(Clone)]
pub struct HttpRequest {
    url: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    timeout: Duration,
}

impl std::fmt::Debug for HttpRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let header_names: Vec<&str> = self.headers.iter().map(|(name, _)| name.as_str()).collect();
        formatter
            .debug_struct("HttpRequest")
            .field("url", &self.url)
            .field("headers", &header_names)
            .field("body_len", &self.body.len())
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl HttpRequest {
    /// Creates a request.
    #[must_use]
    pub fn new(
        url: impl Into<String>,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
        timeout: Duration,
    ) -> Self {
        Self {
            url: url.into(),
            headers,
            body,
            timeout,
        }
    }

    /// Destination URL.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Header name/value pairs in send order.
    #[must_use]
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// Opaque request body.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Per-attempt timeout.
    #[must_use]
    pub fn timeout(&self) -> Duration {
        self.timeout
    }
}
