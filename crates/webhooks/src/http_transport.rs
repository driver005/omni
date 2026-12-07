use errors::AppError;

use crate::{HttpRequest, HttpResponse};

/// Minimal outbound HTTP seam.
///
/// [`crate::MerchantWebhookClient`] depends on this trait instead of `reqwest` directly, so
/// retry and header behavior can be tested without network access. Implementations must not
/// log the request body.
#[async_trait::async_trait]
pub trait HttpTransport: Send + Sync {
    /// Performs one POST attempt.
    ///
    /// A transport error means the request may or may not have reached the merchant; the
    /// client treats it as retryable.
    async fn post(&self, request: HttpRequest) -> Result<HttpResponse, AppError>;
}
