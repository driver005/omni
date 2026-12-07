use errors::AppError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::checks::Checks;

/// Blind create-payout request. The destination and amount travel sealed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatePayout {
    pub merchant_id: Uuid,
    pub idempotency_key: String,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
    pub result_key_id: String,
    pub connector_id: String,
}

impl CreatePayout {
    /// Builds and validates a request.
    ///
    /// # Errors
    ///
    /// See [`Self::validate`].
    pub fn new(
        merchant_id: Uuid,
        idempotency_key: impl Into<String>,
        payload_ciphertext: impl Into<String>,
        payload_key_id: impl Into<String>,
        result_key_id: impl Into<String>,
        connector_id: impl Into<String>,
    ) -> Result<Self, AppError> {
        let request = Self {
            merchant_id,
            idempotency_key: idempotency_key.into(),
            payload_ciphertext: payload_ciphertext.into(),
            payload_key_id: payload_key_id.into(),
            result_key_id: result_key_id.into(),
            connector_id: connector_id.into(),
        };
        request.validate()?;
        Ok(request)
    }

    /// Validates ciphertext, key ids and the idempotency key.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a blank value or a malformed idempotency key.
    pub fn validate(&self) -> Result<(), AppError> {
        Checks::ciphertext(&self.payload_ciphertext, "payload_ciphertext")?;
        Checks::text(&self.payload_key_id, "payload_key_id")?;
        Checks::text(&self.result_key_id, "result_key_id")?;
        Checks::text(&self.connector_id, "connector_id")?;
        Checks::idempotency_key(&self.idempotency_key)
    }
}
