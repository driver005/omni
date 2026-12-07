use std::time::Duration;

use contracts::ResultRequest;
use errors::{AppError, ErrorKind};

use crate::WebhookSigner;

/// HTTP client for result webhooks.
///
/// Delivery is best effort: one request, then one retry on transport errors or non-2xx
/// responses. No payload content is logged; only the URL and the task id.
pub struct WebhookClient {
    http: reqwest::Client,
    signer: Option<WebhookSigner>,
    retries: u32,
    timeout: Duration,
}

impl WebhookClient {
    /// Starts building a client.
    #[must_use]
    pub fn builder() -> crate::WebhookClientBuilder {
        crate::WebhookClientBuilder::new()
    }

    /// Wires the client from the builder.
    #[must_use]
    pub(crate) fn from_parts(
        http: reqwest::Client,
        signer: Option<WebhookSigner>,
        retries: u32,
        timeout: Duration,
    ) -> Self {
        Self {
            http,
            signer,
            retries,
            timeout,
        }
    }

    /// Delivers one result request, signing it first when a signer is configured.
    pub async fn deliver(&self, url: &str, request: &ResultRequest) -> Result<(), AppError> {
        let mut body = request.clone();
        if let Some(signer) = self.signer.as_ref() {
            signer.sign(&mut body)?;
        }

        let attempts = self.retries.saturating_add(1);
        let mut last_error = String::new();
        for attempt in 0..attempts {
            let result = self
                .http
                .post(url)
                .timeout(self.timeout)
                .json(&body)
                .send()
                .await;

            match result {
                Ok(response) if response.status().is_success() => {
                    tracing::debug!(url, task_id = body.task_id, attempt, "webhook delivered");
                    return Ok(());
                }
                Ok(response) => {
                    last_error = format!("webhook returned status {}", response.status());
                }
                Err(error) => {
                    last_error = format!("webhook transport error: {error}");
                }
            }
            tracing::debug!(
                url,
                task_id = body.task_id,
                attempt,
                "webhook delivery attempt failed"
            );
        }

        Err(AppError::request(ErrorKind::Unavailable, last_error))
    }

    /// Configured per-attempt timeout.
    #[must_use]
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Configured retry count.
    #[must_use]
    pub fn retries(&self) -> u32 {
        self.retries
    }

    /// Whether the client signs outgoing bodies.
    #[must_use]
    pub fn is_signing(&self) -> bool {
        self.signer.is_some()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::WebhookClient;

    #[test]
    fn builder_applies_timeout_and_single_retry() {
        let client = WebhookClient::builder()
            .timeout(Duration::from_millis(250))
            .secret("webhook-secret-0123456789")
            .expect("signer")
            .build()
            .expect("client builds");

        assert_eq!(client.timeout(), Duration::from_millis(250));
        assert_eq!(client.retries(), 1);
        assert!(client.is_signing());
    }

    #[test]
    fn unsigned_client_is_allowed() {
        let client = WebhookClient::builder().build().expect("client builds");
        assert!(!client.is_signing());
    }

    #[test]
    fn retry_count_is_capped_at_one() {
        let client = WebhookClient::builder()
            .retries(9)
            .build()
            .expect("client builds");
        assert_eq!(client.retries(), 1);
    }
}
