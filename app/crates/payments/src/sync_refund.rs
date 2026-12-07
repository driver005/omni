use errors::AppError;

use crate::checks::Checks;

/// Blind provider-sync request for one refund.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SyncRefund {
    pub refund_id: uuid::Uuid,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
}

impl SyncRefund {
    /// Builds and validates a refund sync request.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for missing ciphertext or key ids.
    pub fn new(
        refund_id: uuid::Uuid,
        payload_ciphertext: impl Into<String>,
        payload_key_id: impl Into<String>,
    ) -> Result<Self, AppError> {
        let request = Self {
            refund_id,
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
