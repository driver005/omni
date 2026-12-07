use errors::AppError;
use uuid::Uuid;

use crate::idempotency::IdempotencyKey;
use crate::payment_intent::PaymentIntent;

/// Fluent builder for [`PaymentIntent`].
#[derive(Debug, Default, Clone)]
pub struct PaymentIntentBuilder {
    merchant_id: Option<Uuid>,
    idempotency_key: Option<IdempotencyKey>,
}

impl PaymentIntentBuilder {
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

    /// Sets the replay key.
    #[must_use]
    pub fn idempotency_key(mut self, value: IdempotencyKey) -> Self {
        self.idempotency_key = Some(value);
        self
    }

    /// Builds the intent.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when `merchant_id` is missing.
    pub fn build(self) -> Result<PaymentIntent, AppError> {
        let merchant_id = self
            .merchant_id
            .ok_or_else(|| AppError::bad_request("payment intent merchant_id is required"))?;
        let idempotency_key = self
            .idempotency_key
            .ok_or_else(|| AppError::bad_request("payment intent idempotency_key is required"))?;
        Ok(PaymentIntent::new(merchant_id, idempotency_key))
    }
}
