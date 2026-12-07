use chrono::{DateTime, Utc};
use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;
use crate::dispute_status::DisputeStatus;

/// Dispute opened against a payment. Evidence is optional and always sealed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispute {
    id: Uuid,
    payment_intent_id: Uuid,
    status: DisputeStatus,
    evidence_ciphertext: Option<String>,
    evidence_key_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Dispute {
    /// Creates a dispute in [`DisputeStatus::Opened`] without evidence.
    #[must_use]
    pub fn new(payment_intent_id: Uuid) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            payment_intent_id,
            status: DisputeStatus::Opened,
            evidence_ciphertext: None,
            evidence_key_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Starts a fluent builder.
    #[must_use]
    pub fn builder() -> crate::DisputeBuilder {
        crate::DisputeBuilder::new()
    }

    /// Dispute id.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Disputed payment intent id.
    #[must_use]
    pub fn payment_intent_id(&self) -> Uuid {
        self.payment_intent_id
    }

    /// Current lifecycle state.
    #[must_use]
    pub fn status(&self) -> DisputeStatus {
        self.status
    }

    /// Sealed evidence, when the merchant submitted any.
    #[must_use]
    pub fn evidence_ciphertext(&self) -> Option<&str> {
        self.evidence_ciphertext.as_deref()
    }

    /// Key id for the sealed evidence.
    #[must_use]
    pub fn evidence_key_id(&self) -> Option<&str> {
        self.evidence_key_id.as_deref()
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

    /// Attaches sealed evidence.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the ciphertext or key id is blank, or the dispute is
    /// already closed.
    pub fn attach_evidence(
        &mut self,
        evidence_ciphertext: impl Into<String>,
        evidence_key_id: impl Into<String>,
    ) -> Result<(), AppError> {
        if self.status.is_terminal() {
            return Err(AppError::conflict("closed dispute cannot accept evidence"));
        }
        let evidence_ciphertext = evidence_ciphertext.into();
        let evidence_key_id = evidence_key_id.into();
        Checks::ciphertext(&evidence_ciphertext, "evidence_ciphertext")?;
        Checks::text(&evidence_key_id, "evidence_key_id")?;
        self.evidence_ciphertext = Some(evidence_ciphertext);
        self.evidence_key_id = Some(evidence_key_id);
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Applies `next` when the transition table allows it.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::conflict`] for an illegal edge.
    pub fn transition(&mut self, next: DisputeStatus) -> Result<(), AppError> {
        if !self.status.can_transition(&next) {
            return Err(AppError::conflict(format!(
                "dispute cannot transition from {} to {}",
                self.status.as_str(),
                next.as_str()
            )));
        }
        self.status = next;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Moves the dispute to [`DisputeStatus::UnderReview`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be reviewed.
    pub fn review(&mut self) -> Result<(), AppError> {
        self.transition(DisputeStatus::UnderReview)
    }

    /// Moves the dispute to [`DisputeStatus::Won`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be won.
    pub fn win(&mut self) -> Result<(), AppError> {
        self.transition(DisputeStatus::Won)
    }

    /// Moves the dispute to [`DisputeStatus::Lost`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be lost.
    pub fn lose(&mut self) -> Result<(), AppError> {
        self.transition(DisputeStatus::Lost)
    }

    /// Moves the dispute to [`DisputeStatus::Closed`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be closed.
    pub fn close(&mut self) -> Result<(), AppError> {
        self.transition(DisputeStatus::Closed)
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;
    use uuid::Uuid;

    use super::Dispute;
    use crate::DisputeStatus;

    fn dispute() -> Dispute {
        Dispute::new(Uuid::now_v7())
    }

    #[test]
    fn new_opens_dispute_without_evidence() {
        let dispute = dispute();
        assert_eq!(dispute.status(), DisputeStatus::Opened);
        assert!(dispute.evidence_ciphertext().is_none());
        assert!(dispute.evidence_key_id().is_none());
    }

    #[test]
    fn builder_builds_and_rejects_missing_payment_id() {
        assert!(Dispute::builder().build().is_err());
        let built = Dispute::builder()
            .payment_intent_id(Uuid::now_v7())
            .build()
            .expect("build");
        assert_eq!(built.status(), DisputeStatus::Opened);
    }

    #[test]
    fn builder_accepts_sealed_evidence() {
        let built = Dispute::builder()
            .payment_intent_id(Uuid::now_v7())
            .evidence_ciphertext("sealed-evidence")
            .evidence_key_id("ck_1")
            .build()
            .expect("build");
        assert_eq!(built.evidence_ciphertext(), Some("sealed-evidence"));
    }

    #[test]
    fn builder_rejects_partial_evidence() {
        let result = Dispute::builder()
            .payment_intent_id(Uuid::now_v7())
            .evidence_ciphertext("sealed-evidence")
            .build();
        assert!(result.is_err());
    }

    #[test]
    fn review_then_win_then_close() {
        let mut dispute = dispute();
        dispute.review().expect("review");
        dispute.win().expect("win");
        dispute.close().expect("close");
        assert_eq!(dispute.status(), DisputeStatus::Closed);
    }

    #[test]
    fn closed_dispute_rejects_review() {
        let mut dispute = dispute();
        dispute.close().expect("close");
        assert_eq!(
            dispute.review().expect_err("terminal").kind(),
            ErrorKind::Conflict
        );
    }

    #[test]
    fn closed_dispute_rejects_evidence() {
        let mut dispute = dispute();
        dispute.close().expect("close");
        assert_eq!(
            dispute
                .attach_evidence("sealed", "ck_1")
                .expect_err("terminal")
                .kind(),
            ErrorKind::Conflict
        );
    }
}
