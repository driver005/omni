use errors::AppError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::checks::Checks;

/// Blind confirm-payment request. The client re-seals the payment method payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmPayment {
    pub payment_id: Uuid,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
}

impl ConfirmPayment {
    /// Builds and validates a request.
    ///
    /// # Errors
    ///
    /// See [`Self::validate`].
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

    /// Checks ciphertext presence and key id.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a blank ciphertext or key id.
    pub fn validate(&self) -> Result<(), AppError> {
        Checks::ciphertext(&self.payload_ciphertext, "payload_ciphertext")?;
        Checks::text(&self.payload_key_id, "payload_key_id")
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::ConfirmPayment;

    fn valid() -> ConfirmPayment {
        ConfirmPayment::new(Uuid::now_v7(), "sealed-payload", "ck_1").expect("valid request")
    }

    #[test]
    fn accepts_valid_request() {
        let request = valid();
        assert_eq!(request.payload_key_id, "ck_1");
    }

    #[test]
    fn rejects_empty_ciphertext() {
        assert!(ConfirmPayment::new(Uuid::now_v7(), "", "ck_1").is_err());
    }

    #[test]
    fn rejects_empty_key_id() {
        assert!(ConfirmPayment::new(Uuid::now_v7(), "sealed", "  ").is_err());
    }

    #[test]
    fn roundtrips_through_json() {
        let request = valid();
        let encoded = serde_json::to_string(&request).expect("serialize");
        let decoded: ConfirmPayment = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, request);
    }
}
