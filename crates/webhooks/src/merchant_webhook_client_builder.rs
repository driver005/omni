use std::sync::Arc;
use std::time::Duration;

use errors::AppError;

use crate::{HttpTransport, MerchantWebhookClient, MerchantWebhookSigner, ReqwestTransport};

/// Builder for [`MerchantWebhookClient`].
///
/// Defaults: 5s timeout, 3 retries, 250ms exponential backoff capped at 30s. The retry count
/// is capped at 5.
#[derive(Default)]
pub struct MerchantWebhookClientBuilder {
    url: Option<String>,
    signer: Option<MerchantWebhookSigner>,
    transport: Option<Arc<dyn HttpTransport>>,
    timeout: Option<Duration>,
    retries: Option<u32>,
    backoff_base: Option<Duration>,
    backoff_cap: Option<Duration>,
}

impl MerchantWebhookClientBuilder {
    /// Starts with defaults and no destination.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the merchant endpoint.
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Signs deliveries with this secret.
    pub fn secret(self, secret: impl AsRef<[u8]>) -> Result<Self, AppError> {
        Ok(self.signer(MerchantWebhookSigner::new(secret)?))
    }

    /// Signs deliveries with a prepared signer.
    #[must_use]
    pub fn signer(mut self, signer: MerchantWebhookSigner) -> Self {
        self.signer = Some(signer);
        self
    }

    /// Replaces the transport. Used by tests and by callers with a shared HTTP stack.
    #[must_use]
    pub fn transport(mut self, transport: Arc<dyn HttpTransport>) -> Self {
        self.transport = Some(transport);
        self
    }

    /// Sets the per-attempt timeout.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Sets retries after the first attempt. Values above 5 are capped.
    #[must_use]
    pub fn retries(mut self, retries: u32) -> Self {
        self.retries = Some(retries.min(5));
        self
    }

    /// Sets the exponential backoff base and ceiling.
    #[must_use]
    pub fn backoff(mut self, base: Duration, cap: Duration) -> Self {
        self.backoff_base = Some(base);
        self.backoff_cap = Some(cap.max(base));
        self
    }

    /// Builds the client.
    pub fn build(self) -> Result<MerchantWebhookClient, AppError> {
        let url = self.url.unwrap_or_default();
        if url.trim().is_empty() {
            return Err(AppError::Configuration(
                "merchant webhook url is required".to_owned(),
            ));
        }
        let signer = self.signer.ok_or_else(|| {
            AppError::Configuration("merchant webhook secret is required".to_owned())
        })?;
        let timeout = self.timeout.unwrap_or(Duration::from_secs(5));
        if timeout.is_zero() {
            return Err(AppError::Configuration(
                "merchant webhook timeout must be positive".to_owned(),
            ));
        }
        let backoff_base = self.backoff_base.unwrap_or(Duration::from_millis(250));
        let backoff_cap = self.backoff_cap.unwrap_or(Duration::from_secs(30));
        if backoff_base.is_zero() {
            return Err(AppError::Configuration(
                "merchant webhook backoff must be positive".to_owned(),
            ));
        }
        let transport: Arc<dyn HttpTransport> = match self.transport {
            Some(transport) => transport,
            None => Arc::new(ReqwestTransport::new()?),
        };

        Ok(MerchantWebhookClient::from_parts(
            transport,
            signer,
            url,
            timeout,
            self.retries.unwrap_or(3),
            backoff_base,
            backoff_cap.max(backoff_base),
        ))
    }
}
