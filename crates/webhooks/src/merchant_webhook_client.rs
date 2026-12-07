use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use errors::{AppError, ErrorKind};

use crate::{HttpRequest, HttpTransport, MerchantWebhookSigner};

/// Merchant-facing webhook client with signed, retried delivery.
///
/// Each delivery signs `"{timestamp}.{body}"` once and reuses that signature across
/// attempts, so a retry is idempotent for the receiver. Only 429, 5xx and transport failures
/// are retried; other 4xx responses fail immediately. The body is never logged.
pub struct MerchantWebhookClient {
    transport: Arc<dyn HttpTransport>,
    signer: MerchantWebhookSigner,
    url: String,
    timeout: Duration,
    retries: u32,
    backoff_base: Duration,
    backoff_cap: Duration,
}

impl MerchantWebhookClient {
    /// Starts building a client.
    #[must_use]
    pub fn builder() -> crate::MerchantWebhookClientBuilder {
        crate::MerchantWebhookClientBuilder::new()
    }

    /// Wires the client from the builder.
    #[must_use]
    pub(crate) fn from_parts(
        transport: Arc<dyn HttpTransport>,
        signer: MerchantWebhookSigner,
        url: String,
        timeout: Duration,
        retries: u32,
        backoff_base: Duration,
        backoff_cap: Duration,
    ) -> Self {
        Self {
            transport,
            signer,
            url,
            timeout,
            retries,
            backoff_base,
            backoff_cap,
        }
    }

    /// Delivers one event body to the configured merchant URL.
    ///
    /// Sends `content-type`, `x-event-id`, `x-timestamp` and `x-signature` headers. Returns
    /// an unavailable error after the retry budget is exhausted and an unprocessable error
    /// for a non-retryable rejection.
    pub async fn deliver(&self, event_id: &str, body: &[u8]) -> Result<(), AppError> {
        let timestamp = Utc::now().timestamp();
        let signature = self.signer.sign(timestamp, body);
        let headers = vec![
            ("content-type".to_owned(), "application/json".to_owned()),
            ("x-event-id".to_owned(), event_id.to_owned()),
            ("x-timestamp".to_owned(), timestamp.to_string()),
            ("x-signature".to_owned(), signature),
        ];

        let attempts = self.retries.saturating_add(1);
        let mut last_error = String::new();

        for attempt in 0..attempts {
            let request = HttpRequest::new(
                self.url.clone(),
                headers.clone(),
                body.to_vec(),
                self.timeout,
            );

            match self.transport.post(request).await {
                Ok(response) if response.is_success() => {
                    tracing::debug!(event_id, attempt, "merchant webhook delivered");
                    return Ok(());
                }
                Ok(response) if Self::is_retryable_status(response.status()) => {
                    last_error = format!("merchant webhook returned status {}", response.status());
                }
                Ok(response) => {
                    tracing::warn!(
                        event_id,
                        attempt,
                        status = response.status(),
                        "merchant webhook rejected, not retrying"
                    );
                    return Err(AppError::request(
                        ErrorKind::Unprocessable,
                        format!(
                            "merchant webhook rejected with status {}",
                            response.status()
                        ),
                    ));
                }
                Err(_) => {
                    last_error = "merchant webhook transport error".to_owned();
                }
            }

            tracing::debug!(event_id, attempt, "merchant webhook attempt failed");
            if attempt.saturating_add(1) < attempts {
                tokio::time::sleep(self.backoff_delay(attempt)).await;
            }
        }

        Err(AppError::request(
            ErrorKind::Unavailable,
            format!("merchant webhook delivery failed after {attempts} attempts: {last_error}"),
        ))
    }

    /// Configured destination URL.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Configured per-attempt timeout.
    #[must_use]
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Configured retry count, excluding the first attempt.
    #[must_use]
    pub fn retries(&self) -> u32 {
        self.retries
    }

    /// Configured exponential backoff base.
    #[must_use]
    pub fn backoff_base(&self) -> Duration {
        self.backoff_base
    }

    /// Configured backoff ceiling.
    #[must_use]
    pub fn backoff_cap(&self) -> Duration {
        self.backoff_cap
    }

    fn is_retryable_status(status: u16) -> bool {
        status == 429 || (500..600).contains(&status)
    }

    fn backoff_delay(&self, attempt: u32) -> Duration {
        let factor = 2u32.saturating_pow(attempt);
        self.backoff_base
            .saturating_mul(factor)
            .min(self.backoff_cap)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use errors::{AppError, ErrorKind};

    use crate::{
        HttpRequest, HttpResponse, HttpTransport, MerchantWebhookClient, MerchantWebhookSigner,
    };

    const SECRET: &str = "merchant-secret-0123456789";
    const URL: &str = "https://merchant.example/hooks";

    struct MockTransport {
        requests: Mutex<Vec<HttpRequest>>,
        replies: Mutex<VecDeque<Result<HttpResponse, AppError>>>,
    }

    impl MockTransport {
        fn new(replies: Vec<Result<HttpResponse, AppError>>) -> Self {
            Self {
                requests: Mutex::new(Vec::new()),
                replies: Mutex::new(replies.into()),
            }
        }

        fn requests(&self) -> Vec<HttpRequest> {
            self.requests
                .lock()
                .map(|guard| guard.clone())
                .unwrap_or_default()
        }
    }

    #[async_trait::async_trait]
    impl HttpTransport for MockTransport {
        async fn post(&self, request: HttpRequest) -> Result<HttpResponse, AppError> {
            self.requests
                .lock()
                .map_err(|_| AppError::internal("request log poisoned"))?
                .push(request);
            self.replies
                .lock()
                .map_err(|_| AppError::internal("reply queue poisoned"))?
                .pop_front()
                .unwrap_or(Ok(HttpResponse::new(500)))
        }
    }

    fn client(transport: Arc<MockTransport>, retries: u32) -> MerchantWebhookClient {
        MerchantWebhookClient::builder()
            .url(URL)
            .secret(SECRET)
            .expect("signer")
            .timeout(Duration::from_millis(50))
            .retries(retries)
            .backoff(Duration::from_millis(1), Duration::from_millis(2))
            .transport(transport)
            .build()
            .expect("client builds")
    }

    fn header<'a>(request: &'a HttpRequest, name: &str) -> Option<&'a str> {
        request
            .headers()
            .iter()
            .find(|(key, _)| key.as_str() == name)
            .map(|(_, value)| value.as_str())
    }

    #[tokio::test]
    async fn deliver_posts_signed_headers_and_body() {
        let transport = Arc::new(MockTransport::new(vec![Ok(HttpResponse::new(200))]));
        let client = client(transport.clone(), 0);
        let body = br#"{"event":"paid"}"#;

        client.deliver("evt-1", body).await.expect("delivered");

        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        assert_eq!(request.url(), URL);
        assert_eq!(request.body(), body);
        assert_eq!(header(request, "content-type"), Some("application/json"));
        assert_eq!(header(request, "x-event-id"), Some("evt-1"));

        let timestamp: i64 = header(request, "x-timestamp")
            .expect("timestamp header")
            .parse()
            .expect("numeric timestamp");
        let signature = header(request, "x-signature").expect("signature header");
        let signer = MerchantWebhookSigner::new(SECRET).expect("signer");
        assert!(signer.verify(timestamp, body, signature));
    }

    #[tokio::test]
    async fn retries_on_429_then_succeeds() {
        let transport = Arc::new(MockTransport::new(vec![
            Ok(HttpResponse::new(429)),
            Ok(HttpResponse::new(200)),
        ]));
        let client = client(transport.clone(), 2);

        client.deliver("evt-1", b"body").await.expect("delivered");
        assert_eq!(transport.requests().len(), 2);
    }

    #[tokio::test]
    async fn retries_on_5xx_until_the_budget_is_exhausted() {
        let transport = Arc::new(MockTransport::new(vec![
            Ok(HttpResponse::new(503)),
            Ok(HttpResponse::new(500)),
        ]));
        let client = client(transport.clone(), 1);

        let error = client
            .deliver("evt-1", b"body")
            .await
            .expect_err("must fail");
        assert_eq!(error.kind(), ErrorKind::Unavailable);
        assert_eq!(transport.requests().len(), 2);
    }

    #[tokio::test]
    async fn does_not_retry_on_a_client_error() {
        let transport = Arc::new(MockTransport::new(vec![Ok(HttpResponse::new(400))]));
        let client = client(transport.clone(), 4);

        let error = client
            .deliver("evt-1", b"body")
            .await
            .expect_err("must fail");
        assert_eq!(error.kind(), ErrorKind::Unprocessable);
        assert_eq!(transport.requests().len(), 1);
    }

    #[tokio::test]
    async fn retries_on_a_transport_error() {
        let transport = Arc::new(MockTransport::new(vec![
            Err(AppError::internal("connection reset")),
            Ok(HttpResponse::new(201)),
        ]));
        let client = client(transport.clone(), 1);

        client.deliver("evt-1", b"body").await.expect("delivered");
        assert_eq!(transport.requests().len(), 2);
    }

    #[test]
    fn builder_defaults_and_retry_cap() {
        let client = MerchantWebhookClient::builder()
            .url(URL)
            .secret(SECRET)
            .expect("signer")
            .retries(9)
            .build()
            .expect("client builds");

        assert_eq!(client.retries(), 5);
        assert_eq!(client.timeout(), Duration::from_secs(5));
        assert_eq!(client.backoff_base(), Duration::from_millis(250));
        assert_eq!(client.backoff_cap(), Duration::from_secs(30));
        assert_eq!(client.url(), URL);
    }

    #[test]
    fn builder_requires_url_and_secret() {
        assert!(
            MerchantWebhookClient::builder()
                .secret(SECRET)
                .expect("signer")
                .build()
                .is_err()
        );
        assert!(MerchantWebhookClient::builder().url(URL).build().is_err());
    }

    #[test]
    fn backoff_is_exponential_and_capped() {
        let client = MerchantWebhookClient::builder()
            .url(URL)
            .secret(SECRET)
            .expect("signer")
            .backoff(Duration::from_millis(250), Duration::from_secs(1))
            .build()
            .expect("client builds");

        assert_eq!(client.backoff_delay(0), Duration::from_millis(250));
        assert_eq!(client.backoff_delay(1), Duration::from_millis(500));
        assert_eq!(client.backoff_delay(2), Duration::from_secs(1));
        assert_eq!(client.backoff_delay(10), Duration::from_secs(1));
    }
}
