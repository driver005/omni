use chrono::{DateTime, Utc};
use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;
use crate::payout_status::PayoutStatus;

/// Merchant payout. The amount stays sealed end to end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payout {
    id: Uuid,
    merchant_id: Uuid,
    status: PayoutStatus,
    amount_ciphertext: String,
    key_id: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Payout {
    /// Creates a payout in [`PayoutStatus::Pending`].
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the ciphertext or key id is blank.
    pub fn new(
        merchant_id: Uuid,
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
            merchant_id,
            status: PayoutStatus::Pending,
            amount_ciphertext,
            key_id,
            created_at: now,
            updated_at: now,
        })
    }

    /// Starts a fluent builder.
    #[must_use]
    pub fn builder() -> crate::PayoutBuilder {
        crate::PayoutBuilder::new()
    }

    /// Payout id.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Payee merchant id.
    #[must_use]
    pub fn merchant_id(&self) -> Uuid {
        self.merchant_id
    }

    /// Current lifecycle state.
    #[must_use]
    pub fn status(&self) -> PayoutStatus {
        self.status
    }

    /// Sealed payout amount.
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
    pub fn transition(&mut self, next: PayoutStatus) -> Result<(), AppError> {
        if !self.status.can_transition(&next) {
            return Err(AppError::conflict(format!(
                "payout cannot transition from {} to {}",
                self.status.as_str(),
                next.as_str()
            )));
        }
        self.status = next;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Moves the payout to [`PayoutStatus::InTransit`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot move in transit.
    pub fn mark_in_transit(&mut self) -> Result<(), AppError> {
        self.transition(PayoutStatus::InTransit)
    }

    /// Moves the payout to [`PayoutStatus::Paid`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be paid.
    pub fn mark_paid(&mut self) -> Result<(), AppError> {
        self.transition(PayoutStatus::Paid)
    }

    /// Moves the payout to [`PayoutStatus::Failed`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot fail.
    pub fn fail(&mut self) -> Result<(), AppError> {
        self.transition(PayoutStatus::Failed)
    }

    /// Moves the payout to [`PayoutStatus::Cancelled`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be cancelled.
    pub fn cancel(&mut self) -> Result<(), AppError> {
        self.transition(PayoutStatus::Cancelled)
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;
    use uuid::Uuid;

    use super::Payout;
    use crate::PayoutStatus;

    fn payout() -> Payout {
        Payout::new(Uuid::now_v7(), "sealed-amount", "ck_1").expect("payout")
    }

    #[test]
    fn new_starts_pending() {
        let payout = payout();
        assert_eq!(payout.status(), PayoutStatus::Pending);
        assert_eq!(payout.amount_ciphertext(), "sealed-amount");
    }

    #[test]
    fn new_rejects_blank_fields() {
        let id = Uuid::now_v7();
        assert!(Payout::new(id, "", "ck_1").is_err());
        assert!(Payout::new(id, "sealed", "").is_err());
    }

    #[test]
    fn builder_builds_and_rejects_missing_fields() {
        assert!(Payout::builder().build().is_err());
        let built = Payout::builder()
            .merchant_id(Uuid::now_v7())
            .amount_ciphertext("sealed")
            .key_id("ck_1")
            .build()
            .expect("build");
        assert_eq!(built.status(), PayoutStatus::Pending);
    }

    #[test]
    fn in_transit_then_paid() {
        let mut payout = payout();
        payout.mark_in_transit().expect("in transit");
        payout.mark_paid().expect("paid");
        assert_eq!(payout.status(), PayoutStatus::Paid);
    }

    #[test]
    fn paid_without_in_transit_is_conflict() {
        let mut payout = payout();
        assert_eq!(
            payout.mark_paid().expect_err("illegal").kind(),
            ErrorKind::Conflict
        );
    }

    #[test]
    fn cancel_from_pending() {
        let mut payout = payout();
        payout.cancel().expect("cancel");
        assert_eq!(payout.status(), PayoutStatus::Cancelled);
    }

    #[test]
    fn terminate_from_in_transit() {
        let mut payout = payout();
        payout.mark_in_transit().expect("in transit");
        payout.fail().expect("fail");
        assert_eq!(payout.status(), PayoutStatus::Failed);
    }

    #[test]
    fn terminal_state_rejects_further_transitions() {
        let mut payout = payout();
        payout.cancel().expect("cancel");
        assert_eq!(
            payout.mark_in_transit().expect_err("terminal").kind(),
            ErrorKind::Conflict
        );
    }
}
