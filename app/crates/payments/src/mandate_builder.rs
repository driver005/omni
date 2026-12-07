use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;
use crate::mandate::Mandate;

/// Fluent builder for [`Mandate`].
#[derive(Debug, Default, Clone)]
pub struct MandateBuilder {
    merchant_id: Option<Uuid>,
    mandate_ciphertext: Option<String>,
    key_id: Option<String>,
}

impl MandateBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the owning merchant.
    #[must_use]
    pub fn merchant_id(mut self, value: Uuid) -> Self {
        self.merchant_id = Some(value);
        self
    }

    /// Sets the sealed mandate details.
    #[must_use]
    pub fn mandate_ciphertext(mut self, value: impl Into<String>) -> Self {
        self.mandate_ciphertext = Some(value.into());
        self
    }

    /// Sets the key id for the sealed mandate.
    #[must_use]
    pub fn key_id(mut self, value: impl Into<String>) -> Self {
        self.key_id = Some(value.into());
        self
    }

    /// Validates required fields and builds the mandate.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when a required field is missing or blank.
    pub fn build(self) -> Result<Mandate, AppError> {
        let merchant_id = self
            .merchant_id
            .ok_or_else(|| AppError::bad_request("mandate merchant_id is required"))?;
        let mandate_ciphertext = self
            .mandate_ciphertext
            .ok_or_else(|| AppError::bad_request("mandate mandate_ciphertext is required"))?;
        let key_id = self
            .key_id
            .ok_or_else(|| AppError::bad_request("mandate key_id is required"))?;
        Checks::ciphertext(&mandate_ciphertext, "mandate_ciphertext")?;
        Checks::text(&key_id, "key_id")?;
        Mandate::new(merchant_id, mandate_ciphertext, key_id)
    }
}
