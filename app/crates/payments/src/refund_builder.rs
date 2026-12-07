use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;
use crate::refund::Refund;

/// Fluent builder for [`Refund`].
#[derive(Debug, Default, Clone)]
pub struct RefundBuilder {
    payment_intent_id: Option<Uuid>,
    amount_ciphertext: Option<String>,
    key_id: Option<String>,
}

impl RefundBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the refunded payment intent.
    #[must_use]
    pub fn payment_intent_id(mut self, value: Uuid) -> Self {
        self.payment_intent_id = Some(value);
        self
    }

    /// Sets the sealed refund amount.
    #[must_use]
    pub fn amount_ciphertext(mut self, value: impl Into<String>) -> Self {
        self.amount_ciphertext = Some(value.into());
        self
    }

    /// Sets the key id for the sealed amount.
    #[must_use]
    pub fn key_id(mut self, value: impl Into<String>) -> Self {
        self.key_id = Some(value.into());
        self
    }

    /// Validates required fields and builds the refund.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when a required field is missing or blank.
    pub fn build(self) -> Result<Refund, AppError> {
        let payment_intent_id = self
            .payment_intent_id
            .ok_or_else(|| AppError::bad_request("refund payment_intent_id is required"))?;
        let amount_ciphertext = self
            .amount_ciphertext
            .ok_or_else(|| AppError::bad_request("refund amount_ciphertext is required"))?;
        let key_id = self
            .key_id
            .ok_or_else(|| AppError::bad_request("refund key_id is required"))?;
        Checks::ciphertext(&amount_ciphertext, "amount_ciphertext")?;
        Checks::text(&key_id, "key_id")?;
        Refund::new(payment_intent_id, amount_ciphertext, key_id)
    }
}
