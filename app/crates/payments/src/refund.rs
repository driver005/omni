use chrono::{DateTime, Utc};
use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;
use crate::refund_status::RefundStatus;

/// Refund request against a captured payment.
///
/// The amount is ciphertext: the server routes the refund without learning how much it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refund {
    id: Uuid,
    payment_intent_id: Uuid,
    status: RefundStatus,
    amount_ciphertext: String,
    key_id: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Refund {
    /// Creates a refund in [`RefundStatus::Pending`].
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the ciphertext or key id is blank.
    pub fn new(
        payment_intent_id: Uuid,
        amount_ciphertext: impl Into<String>,
        key_id: impl Into<String>,
    ) -> Result<Self, AppError> {
        let amount_ciphertext = amount_ciphertext.into();
        let key_id = key_id.into();
        Checks::ciphertext(&amount_ciphertext, "amount_ciphertext")?;
        Checks::text(&key_id, "key_id")?;
        let now = Utc::now();
        Ok(Self {
            id: Uuid::now_v7(),
            payment_intent_id,
            status: RefundStatus::Pending,
            amount_ciphertext,
            key_id,
            created_at: now,
            updated_at: now,
        })
    }

    /// Starts a fluent builder.
    #[must_use]
    pub fn builder() -> crate::RefundBuilder {
        crate::RefundBuilder::new()
    }

    /// Refund id.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Refunded payment intent id.
    #[must_use]
    pub fn payment_intent_id(&self) -> Uuid {
        self.payment_intent_id
    }

    /// Current lifecycle state.
    #[must_use]
    pub fn status(&self) -> RefundStatus {
        self.status
    }

    /// Sealed refund amount.
    #[must_use]
    pub fn amount_ciphertext(&self) -> &str {
        &self.amount_ciphertext
    }

    /// Key id for the sealed amount.
    #[must_use]
    pub fn key_id(&self) -> &str {
        &self.key_id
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
    pub fn transition(&mut self, next: RefundStatus) -> Result<(), AppError> {
        if !self.status.can_transition(&next) {
            return Err(AppError::conflict(format!(
                "refund cannot transition from {} to {}",
                self.status.as_str(),
                next.as_str()
            )));
        }
        self.status = next;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Marks the refund as [`RefundStatus::Succeeded`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the refund is already terminal.
    pub fn succeed(&mut self) -> Result<(), AppError> {
        self.transition(RefundStatus::Succeeded)
    }

    /// Marks the refund as [`RefundStatus::Failed`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the refund is already terminal.
    pub fn fail(&mut self) -> Result<(), AppError> {
        self.transition(RefundStatus::Failed)
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;
    use uuid::Uuid;

    use super::Refund;
    use crate::RefundStatus;

    fn refund() -> Refund {
        Refund::new(Uuid::now_v7(), "sealed-amount", "ck_1").expect("refund")
    }

    #[test]
    fn new_starts_pending_with_ciphertext() {
        let refund = refund();
        assert_eq!(refund.status(), RefundStatus::Pending);
        assert_eq!(refund.amount_ciphertext(), "sealed-amount");
        assert_eq!(refund.key_id(), "ck_1");
        assert_eq!(refund.created_at(), refund.updated_at());
    }

    #[test]
    fn new_rejects_blank_ciphertext_and_key() {
        let id = Uuid::now_v7();
        assert!(Refund::new(id, "", "ck_1").is_err());
        assert!(Refund::new(id, "sealed", " ").is_err());
    }

    #[test]
    fn builder_builds_and_rejects_missing_fields() {
        assert!(Refund::builder().build().is_err());
        let built = Refund::builder()
            .payment_intent_id(Uuid::now_v7())
            .amount_ciphertext("sealed")
            .key_id("ck_1")
            .build()
            .expect("build");
        assert_eq!(built.status(), RefundStatus::Pending);
    }

    #[test]
    fn succeed_from_pending() {
        let mut refund = refund();
        refund.succeed().expect("succeed");
        assert_eq!(refund.status(), RefundStatus::Succeeded);
        assert!(refund.status().is_terminal());
    }

    #[test]
    fn fail_from_pending() {
        let mut refund = refund();
        refund.fail().expect("fail");
        assert_eq!(refund.status(), RefundStatus::Failed);
    }

    #[test]
    fn terminal_refund_rejects_succeed_and_fail() {
        let mut refund = refund();
        refund.succeed().expect("succeed");
        assert_eq!(
            refund.fail().expect_err("terminal").kind(),
            ErrorKind::Conflict
        );
        assert_eq!(
            refund.succeed().expect_err("terminal").kind(),
            ErrorKind::Conflict
        );
    }
}
