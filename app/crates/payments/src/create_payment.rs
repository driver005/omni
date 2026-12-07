use errors::AppError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::checks::Checks;

/// Blind create-payment request.
///
/// The payload is sealed client-side; the server only routes ciphertext and key ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatePayment {
    pub merchant_id: Uuid,
    pub idempotency_key: String,
    pub payload_ciphertext: String,
    pub payload_key_id: String,
    pub result_key_id: String,
    pub connector_id: String,
}

impl CreatePayment {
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
        Checks::text(&self.connector_id, "connector_id")?;
        Checks::idempotency_key(&self.idempotency_key)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::CreatePayment;

    fn valid() -> CreatePayment {
        CreatePayment::new(
            Uuid::now_v7(),
            "order_123",
            "sealed-payload",
            "ck_1",
            "rk_1",
            "stripe",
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
        assert!(
            CreatePayment::new(Uuid::now_v7(), "order_123", "", "ck_1", "rk_1", "stripe").is_err()
        );
    }

    #[test]
    fn rejects_empty_key_ids() {
        assert!(
            CreatePayment::new(Uuid::now_v7(), "order_123", "sealed", " ", "rk_1", "stripe")
                .is_err()
        );
        assert!(
            CreatePayment::new(Uuid::now_v7(), "order_123", "sealed", "ck_1", "", "stripe")
                .is_err()
        );
    }

    #[test]
    fn rejects_short_idempotency_key() {
        assert!(
            CreatePayment::new(Uuid::now_v7(), "short", "sealed", "ck_1", "rk_1", "stripe")
                .is_err()
        );
    }

    #[test]
    fn rejects_illegal_idempotency_characters() {
        assert!(
            CreatePayment::new(
                Uuid::now_v7(),
                "order 123!",
                "sealed",
                "ck_1",
                "rk_1",
                "stripe"
            )
            .is_err()
        );
    }

    #[test]
    fn roundtrips_through_json() {
        let request = valid();
        let encoded = serde_json::to_string(&request).expect("serialize");
        let decoded: CreatePayment = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, request);
    }

    #[test]
    fn deserialized_request_can_be_validated() {
        let encoded = serde_json::to_string(&valid()).expect("serialize");
        let decoded: CreatePayment = serde_json::from_str(&encoded).expect("deserialize");
        assert!(decoded.validate().is_ok());
    }
}
