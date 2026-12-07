use errors::AppError;

/// Request to register one merchant webhook endpoint.
///
/// The URL and signing secret are encrypted before they reach the database; the secret is never
/// returned by any endpoint.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CreateWebhookEndpoint {
    pub merchant_id: String,
    pub url: String,
    pub secret: String,
    #[serde(default)]
    pub event_types: Vec<String>,
}

impl CreateWebhookEndpoint {
    /// Validates the merchant id, URL scheme, secret length and event topics.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a malformed merchant id, a non-HTTP URL, a short secret or
    /// a blank event topic.
    pub fn validate(&self) -> Result<(), AppError> {
        uuid::Uuid::parse_str(&self.merchant_id)
            .map_err(|_| AppError::bad_request("merchant_id must be a UUID"))?;
        let url = self.url.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(AppError::bad_request(
                "webhook url must start with http:// or https://",
            ));
        }
        if self.secret.len() < 16 {
            return Err(AppError::bad_request(
                "webhook secret must be at least 16 bytes",
            ));
        }
        for event_type in &self.event_types {
            if event_type.trim().is_empty() {
                return Err(AppError::bad_request("event_types must not contain blanks"));
            }
        }
        Ok(())
    }
}
