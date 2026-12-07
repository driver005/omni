use serde::{Deserialize, Serialize};
use uuid::Uuid;

use errors::AppError;

use crate::checks::Checks;

/// Blind capture request. The capture payload is sealed to the connector worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturePayment {
    pub payment_id: Uuid,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
}

impl CapturePayment {
    /// Builds and validates a capture request.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for missing ciphertext or key ids.
    pub fn new(
        payment_id: Uuid,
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

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::CapturePayment;

    #[test]
    fn roundtrips_through_json() {
        let request =
            CapturePayment::new(Uuid::now_v7(), "sealed-capture", "ck_1").expect("valid request");
        let encoded = serde_json::to_string(&request).expect("serialize");
        let decoded: CapturePayment = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, request);
    }
}
