use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;
use crate::payout::Payout;

/// Fluent builder for [`Payout`].
#[derive(Debug, Default, Clone)]
pub struct PayoutBuilder {
    merchant_id: Option<Uuid>,
    amount_ciphertext: Option<String>,
    key_id: Option<String>,
}

impl PayoutBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the payee merchant.
    #[must_use]
    pub fn merchant_id(mut self, value: Uuid) -> Self {
        self.merchant_id = Some(value);
        self
    }

    /// Sets the sealed payout amount.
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

    /// Validates required fields and builds the payout.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when a required field is missing or blank.
    pub fn build(self) -> Result<Payout, AppError> {
        let merchant_id = self
            .merchant_id
            .ok_or_else(|| AppError::bad_request("payout merchant_id is required"))?;
        let amount_ciphertext = self
            .amount_ciphertext
            .ok_or_else(|| AppError::bad_request("payout amount_ciphertext is required"))?;
        let key_id = self
            .key_id
            .ok_or_else(|| AppError::bad_request("payout key_id is required"))?;
        Checks::ciphertext(&amount_ciphertext, "amount_ciphertext")?;
        Checks::text(&key_id, "key_id")?;
        Payout::new(merchant_id, amount_ciphertext, key_id)
    }
}
