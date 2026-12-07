use errors::AppError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::checks::Checks;

/// Blind refund request. The refund amount and reason travel as one sealed payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefundPayment {
    pub payment_id: Uuid,
    pub idempotency_key: String,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
    pub result_key_id: String,
}

impl RefundPayment {
    /// Builds and validates a request.
    ///
    /// # Errors
    ///
    /// See [`Self::validate`].
    pub fn new(
        payment_id: Uuid,
        idempotency_key: impl Into<String>,
        payload_ciphertext: impl Into<String>,
        payload_key_id: impl Into<String>,
        result_key_id: impl Into<String>,
    ) -> Result<Self, AppError> {
        let request = Self {
            payment_id,
            idempotency_key: idempotency_key.into(),
            payload_ciphertext: payload_ciphertext.into(),
            payload_key_id: payload_key_id.into(),
            result_key_id: result_key_id.into(),
        };
        request.validate()?;
        Ok(request)
    }

    /// Checks ciphertext presence, key ids, and idempotency-key shape.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a blank ciphertext or key id, or an invalid idempotency
    /// key.
    pub fn validate(&self) -> Result<(), AppError> {
        Checks::ciphertext(&self.payload_ciphertext, "payload_ciphertext")?;
        Checks::text(&self.payload_key_id, "payload_key_id")?;
        Checks::text(&self.result_key_id, "result_key_id")?;
        Checks::idempotency_key(&self.idempotency_key)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::RefundPayment;

    fn valid() -> RefundPayment {
        RefundPayment::new(
            Uuid::now_v7(),
            "refund_123",
            "sealed-payload",
            "ck_1",
            "rk_1",
        )
        .expect("valid request")
    }

    #[test]
    fn accepts_valid_request() {
        let request = valid();
        assert_eq!(request.payload_ciphertext, "sealed-payload");
    }

    #[test]
    fn rejects_empty_ciphertext() {
        assert!(RefundPayment::new(Uuid::now_v7(), "refund_123", "", "ck_1", "rk_1").is_err());
    }

    #[test]
    fn rejects_empty_key_ids() {
        assert!(RefundPayment::new(Uuid::now_v7(), "refund_123", "sealed", "", "rk_1").is_err());
        assert!(RefundPayment::new(Uuid::now_v7(), "refund_123", "sealed", "ck_1", "").is_err());
    }

    #[test]
    fn rejects_too_long_idempotency_key() {
        let key = "a".repeat(129);
        assert!(RefundPayment::new(Uuid::now_v7(), key, "sealed", "ck_1", "rk_1").is_err());
    }

    #[test]
    fn rejects_illegal_idempotency_characters() {
        assert!(
            RefundPayment::new(Uuid::now_v7(), "refund/123", "sealed", "ck_1", "rk_1").is_err()
        );
    }

    #[test]
    fn roundtrips_through_json() {
        let request = valid();
        let encoded = serde_json::to_string(&request).expect("serialize");
        let decoded: RefundPayment = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, request);
    }
}
