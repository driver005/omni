use chrono::{DateTime, Utc};
use errors::AppError;
use uuid::Uuid;

use crate::payment_attempt_status::PaymentAttemptStatus;

/// One connector attempt made for a payment intent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentAttempt {
    id: Uuid,
    intent_id: Uuid,
    connector_id: String,
    status: PaymentAttemptStatus,
    attempt_number: u32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl PaymentAttempt {
    /// Records a fresh attempt in [`PaymentAttemptStatus::Started`].
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when `connector_id` is blank or `attempt_number` is zero.
    pub fn start(
        intent_id: Uuid,
        connector_id: impl Into<String>,
        attempt_number: u32,
    ) -> Result<Self, AppError> {
        let connector_id = connector_id.into();
        if connector_id.trim().is_empty() {
            return Err(AppError::bad_request("connector_id must not be empty"));
        }
        if attempt_number == 0 {
            return Err(AppError::bad_request("attempt_number must be positive"));
        }
        let now = Utc::now();
        Ok(Self {
            id: Uuid::now_v7(),
            intent_id,
            connector_id,
            status: PaymentAttemptStatus::Started,
            attempt_number,
            created_at: now,
            updated_at: now,
        })
    }

    /// Attempt id.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Owning intent id.
    #[must_use]
    pub fn intent_id(&self) -> Uuid {
        self.intent_id
    }

    /// Connector that handled the attempt.
    #[must_use]
    pub fn connector_id(&self) -> &str {
        &self.connector_id
    }

    /// Current lifecycle state.
    #[must_use]
    pub fn status(&self) -> PaymentAttemptStatus {
        self.status
    }

    /// One-based attempt counter for the intent.
    #[must_use]
    pub fn attempt_number(&self) -> u32 {
        self.attempt_number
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
    pub fn transition(&mut self, next: PaymentAttemptStatus) -> Result<(), AppError> {
        if !self.status.can_transition(&next) {
            return Err(AppError::conflict(format!(
                "payment attempt cannot transition from {} to {}",
                self.status.as_str(),
                next.as_str()
            )));
        }
        self.status = next;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Moves the attempt to [`PaymentAttemptStatus::Authorized`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be authorized.
    pub fn authorize(&mut self) -> Result<(), AppError> {
        self.transition(PaymentAttemptStatus::Authorized)
    }

    /// Moves the attempt to [`PaymentAttemptStatus::Captured`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be captured.
    pub fn capture(&mut self) -> Result<(), AppError> {
        self.transition(PaymentAttemptStatus::Captured)
    }

    /// Moves the attempt to [`PaymentAttemptStatus::Failed`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot fail.
    pub fn fail(&mut self) -> Result<(), AppError> {
        self.transition(PaymentAttemptStatus::Failed)
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;
    use uuid::Uuid;

    use super::PaymentAttempt;
    use crate::PaymentAttemptStatus;

    fn attempt() -> PaymentAttempt {
        PaymentAttempt::start(Uuid::now_v7(), "connector_stripe", 1).expect("start")
    }

    #[test]
    fn start_records_started_attempt() {
        let attempt = attempt();
        assert_eq!(attempt.status(), PaymentAttemptStatus::Started);
        assert_eq!(attempt.connector_id(), "connector_stripe");
        assert_eq!(attempt.attempt_number(), 1);
        assert_eq!(attempt.created_at(), attempt.updated_at());
    }

    #[test]
    fn start_rejects_blank_connector() {
        assert!(PaymentAttempt::start(Uuid::now_v7(), "  ", 1).is_err());
    }

    #[test]
    fn start_rejects_zero_attempt_number() {
        assert!(PaymentAttempt::start(Uuid::now_v7(), "connector_stripe", 0).is_err());
    }

    #[test]
    fn authorize_then_capture_succeeds() {
        let mut attempt = attempt();
        attempt.authorize().expect("authorize");
        assert_eq!(attempt.status(), PaymentAttemptStatus::Authorized);
        attempt.capture().expect("capture");
        assert_eq!(attempt.status(), PaymentAttemptStatus::Captured);
        assert!(attempt.status().is_terminal());
    }

    #[test]
    fn capture_before_authorize_returns_conflict() {
        let mut attempt = attempt();
        let error = attempt.capture().expect_err("illegal capture");
        assert_eq!(error.kind(), ErrorKind::Conflict);
    }

    #[test]
    fn fail_from_started_succeeds() {
        let mut attempt = attempt();
        attempt.fail().expect("fail");
        assert_eq!(attempt.status(), PaymentAttemptStatus::Failed);
    }

    #[test]
    fn terminal_state_rejects_authorize() {
        let mut attempt = attempt();
        attempt.fail().expect("fail");
        let error = attempt.authorize().expect_err("terminal");
        assert_eq!(error.kind(), ErrorKind::Conflict);
    }
}
