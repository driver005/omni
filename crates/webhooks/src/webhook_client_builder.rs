use std::time::Duration;

use errors::AppError;

use crate::{WebhookClient, WebhookSigner};

/// Builder for [`WebhookClient`].
#[derive(Default)]
pub struct WebhookClientBuilder {
    timeout: Option<Duration>,
    signer: Option<WebhookSigner>,
    retries: Option<u32>,
}

impl WebhookClientBuilder {
    /// Starts with defaults: 5s timeout, one retry, no signer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the per-attempt timeout.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Signs outgoing bodies with this secret.
    pub fn secret(mut self, secret: impl AsRef<[u8]>) -> Result<Self, AppError> {
        self.signer = Some(WebhookSigner::new(secret)?);
        Ok(self)
    }

    /// Signs outgoing bodies with a prepared signer.
    #[must_use]
    pub fn signer(mut self, signer: WebhookSigner) -> Self {
        self.signer = Some(signer);
        self
    }

    /// Sets the retry count. Capped at one retry by the relay contract.
    #[must_use]
    pub fn retries(mut self, retries: u32) -> Self {
        self.retries = Some(retries.min(1));
        self
    }

    /// Builds the client.
    pub fn build(self) -> Result<WebhookClient, AppError> {
        let timeout = self.timeout.unwrap_or(Duration::from_secs(5));
        if timeout.is_zero() {
            return Err(AppError::Configuration(
                "webhook timeout must be positive".to_owned(),
            ));
        }
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(AppError::internal)?;

        Ok(WebhookClient::from_parts(
            http,
            self.signer,
            self.retries.unwrap_or(1),
            timeout,
        ))
    }
}
