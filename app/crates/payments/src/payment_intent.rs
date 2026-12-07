use chrono::{DateTime, Utc};
use errors::AppError;
use uuid::Uuid;

use crate::idempotency::IdempotencyKey;
use crate::payment_intent_status::PaymentIntentStatus;

/// Aggregate root of one merchant payment.
///
/// The intent never stores card data: everything the server must not see lives in ciphertext
/// columns owned by the database crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentIntent {
    id: Uuid,
    merchant_id: Uuid,
    status: PaymentIntentStatus,
    idempotency_key: IdempotencyKey,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl PaymentIntent {
    /// Creates an intent in [`PaymentIntentStatus::RequiresPaymentMethod`].
    #[must_use]
    pub fn new(merchant_id: Uuid, idempotency_key: IdempotencyKey) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            merchant_id,
            status: PaymentIntentStatus::RequiresPaymentMethod,
            idempotency_key,
            created_at: now,
            updated_at: now,
        }
    }

    /// Starts a fluent builder.
    #[must_use]
    pub fn builder() -> crate::PaymentIntentBuilder {
        crate::PaymentIntentBuilder::new()
    }

    /// Intent id.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Owning merchant id.
    #[must_use]
    pub fn merchant_id(&self) -> Uuid {
        self.merchant_id
    }

    /// Current lifecycle state.
    #[must_use]
    pub fn status(&self) -> PaymentIntentStatus {
        self.status
    }

    /// Replay key supplied by the merchant.
    #[must_use]
    pub fn idempotency_key(&self) -> &IdempotencyKey {
        &self.idempotency_key
    }

    /// Creation time.
    #[must_use]
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    /// Last state change time.
    #[must_use]
    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    /// Applies `next` when the transition table allows it.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::conflict`] for an illegal edge.
    pub fn transition(&mut self, next: PaymentIntentStatus) -> Result<(), AppError> {
        self.transition_at(next, Utc::now())
    }

    /// Applies `next` at an explicit time, for deterministic replays.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::conflict`] for an illegal edge.
    pub fn transition_at(
        &mut self,
        next: PaymentIntentStatus,
        at: DateTime<Utc>,
    ) -> Result<(), AppError> {
        if !self.status.can_transition(&next) {
            return Err(AppError::conflict(format!(
                "payment intent cannot transition from {} to {}",
                self.status.as_str(),
                next.as_str()
            )));
        }
        self.status = next;
        self.updated_at = at;
        Ok(())
    }

    /// Moves the intent to [`PaymentIntentStatus::Captured`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be captured.
    pub fn capture(&mut self) -> Result<(), AppError> {
        self.transition(PaymentIntentStatus::Captured)
    }

    /// Moves the intent to [`PaymentIntentStatus::Cancelled`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be cancelled.
    pub fn cancel(&mut self) -> Result<(), AppError> {
        self.transition(PaymentIntentStatus::Cancelled)
    }

    /// Moves the intent to [`PaymentIntentStatus::Failed`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot fail.
    pub fn fail(&mut self) -> Result<(), AppError> {
        self.transition(PaymentIntentStatus::Failed)
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use errors::ErrorKind;
    use uuid::Uuid;

    use super::PaymentIntent;
    use crate::IdempotencyKey;
    use crate::PaymentIntentStatus;

    fn intent() -> PaymentIntent {
        let key = IdempotencyKey::new("order_123").expect("valid key");
        PaymentIntent::new(Uuid::now_v7(), key)
    }

    #[test]
    fn new_starts_requires_payment_method() {
        let intent = intent();
        assert_eq!(intent.status(), PaymentIntentStatus::RequiresPaymentMethod);
        assert_eq!(intent.created_at(), intent.updated_at());
        assert_eq!(intent.idempotency_key().as_str(), "order_123");
    }

    #[test]
    fn builder_builds_and_rejects_missing_fields() {
        assert!(PaymentIntent::builder().build().is_err());
        let key = IdempotencyKey::new("order_123").expect("valid key");
        let built = PaymentIntent::builder()
            .merchant_id(Uuid::now_v7())
            .idempotency_key(key)
            .build()
            .expect("build");
        assert_eq!(built.status(), PaymentIntentStatus::RequiresPaymentMethod);
    }

    #[test]
    fn legal_transition_updates_status_and_time() {
        let mut intent = intent();
        let at = Utc::now();
        intent
            .transition_at(PaymentIntentStatus::RequiresConfirmation, at)
            .expect("legal edge");
        assert_eq!(intent.status(), PaymentIntentStatus::RequiresConfirmation);
        assert_eq!(intent.updated_at(), at);
    }

    #[test]
    fn illegal_transition_returns_conflict() {
        let mut intent = intent();
        let error = intent.capture().expect_err("cannot capture immediately");
        assert_eq!(error.kind(), ErrorKind::Conflict);
        assert_eq!(intent.status(), PaymentIntentStatus::RequiresPaymentMethod);
    }

    #[test]
    fn capture_from_authorized_succeeds() {
        let mut intent = intent();
        intent
            .transition(PaymentIntentStatus::RequiresConfirmation)
            .expect("confirm");
        intent
            .transition(PaymentIntentStatus::Authorized)
            .expect("authorize");
        intent.capture().expect("capture");
        assert_eq!(intent.status(), PaymentIntentStatus::Captured);
        assert!(intent.status().is_terminal());
    }

    #[test]
    fn cancel_from_requires_payment_method_succeeds() {
        let mut intent = intent();
        intent.cancel().expect("cancel");
        assert_eq!(intent.status(), PaymentIntentStatus::Cancelled);
    }

    #[test]
    fn fail_from_processing_succeeds() {
        let mut intent = intent();
        intent
            .transition(PaymentIntentStatus::RequiresConfirmation)
            .expect("confirm");
        intent
            .transition(PaymentIntentStatus::Processing)
            .expect("process");
        intent.fail().expect("fail");
        assert_eq!(intent.status(), PaymentIntentStatus::Failed);
    }

    #[test]
    fn terminal_state_rejects_further_transitions() {
        let mut intent = intent();
        intent.cancel().expect("cancel");
        let error = intent.fail().expect_err("terminal");
        assert_eq!(error.kind(), ErrorKind::Conflict);
    }
}
