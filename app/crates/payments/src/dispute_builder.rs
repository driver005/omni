use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;
use crate::dispute::Dispute;

/// Fluent builder for [`Dispute`].
#[derive(Debug, Default, Clone)]
pub struct DisputeBuilder {
    payment_intent_id: Option<Uuid>,
    evidence_ciphertext: Option<String>,
    evidence_key_id: Option<String>,
}

impl DisputeBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the disputed payment intent.
    #[must_use]
    pub fn payment_intent_id(mut self, value: Uuid) -> Self {
        self.payment_intent_id = Some(value);
        self
    }

    /// Sets the sealed evidence.
    #[must_use]
    pub fn evidence_ciphertext(mut self, value: impl Into<String>) -> Self {
        self.evidence_ciphertext = Some(value.into());
        self
    }

    /// Sets the key id for the sealed evidence.
    #[must_use]
    pub fn evidence_key_id(mut self, value: impl Into<String>) -> Self {
        self.evidence_key_id = Some(value.into());
        self
    }

    /// Validates required fields and builds the dispute.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when `payment_intent_id` is missing or the evidence pair is
    /// only half supplied or blank.
    pub fn build(self) -> Result<Dispute, AppError> {
        let payment_intent_id = self
            .payment_intent_id
            .ok_or_else(|| AppError::bad_request("dispute payment_intent_id is required"))?;
        let mut dispute = Dispute::new(payment_intent_id);
        match (self.evidence_ciphertext, self.evidence_key_id) {
            (Some(ciphertext), Some(key_id)) => {
                Checks::ciphertext(&ciphertext, "evidence_ciphertext")?;
                Checks::text(&key_id, "evidence_key_id")?;
                dispute.attach_evidence(ciphertext, key_id)?;
            }
            (None, None) => {}
            _ => {
                return Err(AppError::bad_request(
                    "dispute evidence requires both evidence_ciphertext and evidence_key_id",
                ));
            }
        }
        Ok(dispute)
    }
}
