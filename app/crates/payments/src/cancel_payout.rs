use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;

/// Blind payout-cancel request. The provider reference travels sealed.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CancelPayout {
    pub payout_id: Uuid,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
}

impl CancelPayout {
    /// Builds and validates a cancel request.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for missing ciphertext or key ids.
    pub fn new(
        payout_id: Uuid,
        payload_ciphertext: impl Into<String>,
        payload_key_id: impl Into<String>,
    ) -> Result<Self, AppError> {
        let request = Self {
            payout_id,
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
