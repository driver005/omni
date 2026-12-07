use std::time::Duration;

use errors::AppError;

/// One resolved delivery target: where to send and which secret signs the body.
///
/// The secret is redacted from `Debug` so a stray log line cannot leak it. Endpoints loaded from
/// the database carry their id so delivery attempts can reference them; the environment fallback
/// has no id.
#[derive(Clone)]
pub struct Endpoint {
    id: Option<uuid::Uuid>,
    url: String,
    secret: String,
}

impl Endpoint {
    /// Builds an endpoint.
    #[must_use]
    pub fn new(id: Option<uuid::Uuid>, url: impl Into<String>, secret: impl Into<String>) -> Self {
        Self {
            id,
            url: url.into(),
            secret: secret.into(),
        }
    }

    /// Builds an endpoint from the environment fallback.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when the URL is not absolute.
    pub fn from_fallback(
        url: impl Into<String>,
        secret: impl Into<String>,
    ) -> Result<Self, AppError> {
        let url = url.into();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(AppError::Configuration(
                "APP_MERCHANT_WEBHOOK_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(Self::new(None, url, secret))
    }

    /// Endpoint id, absent for the environment fallback.
    #[must_use]
    pub fn id(&self) -> Option<uuid::Uuid> {
        self.id
    }

    /// Delivery URL.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Signing secret, exposed only to the delivery client.
    #[must_use]
    pub fn secret(&self) -> &str {
        &self.secret
    }

    /// Backoff for one attempt, capped by [`Endpoint::MAX_BACKOFF`].
    #[must_use]
    pub fn backoff(base: Duration, attempt: u32) -> Duration {
        let exponent = attempt.saturating_sub(1).min(9);
        let scaled = base.saturating_mul(1u32 << exponent);
        scaled.min(Self::MAX_BACKOFF)
    }

    /// Largest delay between attempts.
    pub const MAX_BACKOFF: Duration = Duration::from_secs(30);
}

impl std::fmt::Debug for Endpoint {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Endpoint")
            .field("id", &self.id)
            .field("url", &self.url)
            .field("secret", &"<redacted>")
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::endpoint::Endpoint;

    #[test]
    fn backoff_grows_and_is_capped() {
        let base = Duration::from_millis(100);
        assert_eq!(Endpoint::backoff(base, 1), Duration::from_millis(100));
        assert_eq!(Endpoint::backoff(base, 2), Duration::from_millis(200));
        assert_eq!(Endpoint::backoff(base, 3), Duration::from_millis(400));
        assert_eq!(Endpoint::backoff(base, 10), Endpoint::MAX_BACKOFF);
    }

    #[test]
    fn fallback_requires_an_absolute_url() {
        assert!(Endpoint::from_fallback("http://127.0.0.1:9/hook", "secret").is_ok());
        assert!(Endpoint::from_fallback("127.0.0.1/hook", "secret").is_err());
    }

    #[test]
    fn debug_redacts_the_signing_secret() {
        let endpoint = Endpoint::new(None, "https://merchant.test/hook", "whsec_secret");
        let rendered = format!("{endpoint:?}");
        assert!(!rendered.contains("whsec_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
