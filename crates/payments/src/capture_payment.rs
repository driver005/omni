use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Blind capture request. Capturing needs no new ciphertext.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturePayment {
    pub payment_id: Uuid,
}

impl CapturePayment {
    /// Builds a capture request.
    #[must_use]
    pub fn new(payment_id: Uuid) -> Self {
        Self { payment_id }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::CapturePayment;

    #[test]
    fn roundtrips_through_json() {
        let request = CapturePayment::new(Uuid::now_v7());
        let encoded = serde_json::to_string(&request).expect("serialize");
        let decoded: CapturePayment = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, request);
    }
}
