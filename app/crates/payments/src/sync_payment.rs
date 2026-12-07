use errors::AppError;

use crate::checks::Checks;

/// Blind provider-sync request. The connector reference travels sealed, so the server never sees
/// the provider token or the returned state.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SyncPayment {
    pub payment_id: uuid::Uuid,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
}

impl SyncPayment {
    /// Builds and validates a sync request.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for missing ciphertext or key ids.
    pub fn new(
        payment_id: uuid::Uuid,
        payload_ciphertext: impl Into<String>,
        payload_key_id: impl Into<String>,
    ) -> Result<Self, AppError> {
        let request = Self {
            payment_id,
            payload_ciphertext: payload_ciphertext.into(),
            payload_key_id: payload_key_id.into(),
        };
        request.validate()?;
        Ok(request)
    }

    /// Checks ciphertext and key id presence.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for blank values.
    pub fn validate(&self) -> Result<(), AppError> {
        Checks::ciphertext(&self.payload_ciphertext, "payload_ciphertext")?;
        Checks::text(&self.payload_key_id, "payload_key_id")
    }
}
