use errors::AppError;

use crate::checks::Checks;

/// Blind void request. The void reason/payload travels sealed to the connector.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct VoidPayment {
    pub payment_id: uuid::Uuid,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
}

impl VoidPayment {
    /// Builds and validates a void request.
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
