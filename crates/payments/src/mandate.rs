use chrono::{DateTime, Utc};
use errors::AppError;
use uuid::Uuid;

use crate::checks::Checks;
use crate::mandate_status::MandateStatus;

/// Recurring-payment mandate. The mandate details stay sealed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mandate {
    id: Uuid,
    merchant_id: Uuid,
    status: MandateStatus,
    mandate_ciphertext: String,
    key_id: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Mandate {
    /// Creates a mandate in [`MandateStatus::Pending`].
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the ciphertext or key id is blank.
    pub fn new(
        merchant_id: Uuid,
        mandate_ciphertext: impl Into<String>,
        key_id: impl Into<String>,
    ) -> Result<Self, AppError> {
        let mandate_ciphertext = mandate_ciphertext.into();
        let key_id = key_id.into();
        Checks::ciphertext(&mandate_ciphertext, "mandate_ciphertext")?;
        Checks::text(&key_id, "key_id")?;
        let now = Utc::now();
        Ok(Self {
            id: Uuid::now_v7(),
            merchant_id,
            status: MandateStatus::Pending,
            mandate_ciphertext,
            key_id,
            created_at: now,
            updated_at: now,
        })
    }

    /// Starts a fluent builder.
    #[must_use]
    pub fn builder() -> crate::MandateBuilder {
        crate::MandateBuilder::new()
    }

    /// Mandate id.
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
    pub fn status(&self) -> MandateStatus {
        self.status
    }

    /// Sealed mandate details.
    #[must_use]
    pub fn mandate_ciphertext(&self) -> &str {
        &self.mandate_ciphertext
    }

    /// Key id for the sealed mandate.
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
    pub fn transition(&mut self, next: MandateStatus) -> Result<(), AppError> {
        if !self.status.can_transition(&next) {
            return Err(AppError::conflict(format!(
                "mandate cannot transition from {} to {}",
                self.status.as_str(),
                next.as_str()
            )));
        }
        self.status = next;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Moves the mandate to [`MandateStatus::Active`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be activated.
    pub fn activate(&mut self) -> Result<(), AppError> {
        self.transition(MandateStatus::Active)
    }

    /// Moves the mandate to [`MandateStatus::Revoked`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot be revoked.
    pub fn revoke(&mut self) -> Result<(), AppError> {
        self.transition(MandateStatus::Revoked)
    }

    /// Moves the mandate to [`MandateStatus::Expired`].
    ///
    /// # Errors
    ///
    /// Returns a conflict when the current state cannot expire.
    pub fn expire(&mut self) -> Result<(), AppError> {
        self.transition(MandateStatus::Expired)
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;
    use uuid::Uuid;

    use super::Mandate;
    use crate::MandateStatus;

    fn mandate() -> Mandate {
        Mandate::new(Uuid::now_v7(), "sealed-mandate", "ck_1").expect("mandate")
    }

    #[test]
    fn new_starts_pending() {
        let mandate = mandate();
        assert_eq!(mandate.status(), MandateStatus::Pending);
        assert_eq!(mandate.mandate_ciphertext(), "sealed-mandate");
    }

    #[test]
    fn new_rejects_blank_fields() {
        let id = Uuid::now_v7();
        assert!(Mandate::new(id, "", "ck_1").is_err());
        assert!(Mandate::new(id, "sealed", "").is_err());
    }

    #[test]
    fn builder_builds_and_rejects_missing_fields() {
        assert!(Mandate::builder().build().is_err());
        let built = Mandate::builder()
            .merchant_id(Uuid::now_v7())
            .mandate_ciphertext("sealed")
            .key_id("ck_1")
            .build()
            .expect("build");
        assert_eq!(built.status(), MandateStatus::Pending);
    }

    #[test]
    fn activate_then_revoke() {
        let mut mandate = mandate();
        mandate.activate().expect("activate");
        assert_eq!(mandate.status(), MandateStatus::Active);
        mandate.revoke().expect("revoke");
        assert_eq!(mandate.status(), MandateStatus::Revoked);
    }

    #[test]
    fn expire_from_pending() {
        let mut mandate = mandate();
        mandate.expire().expect("expire");
        assert_eq!(mandate.status(), MandateStatus::Expired);
    }

    #[test]
    fn activate_after_revoke_is_conflict() {
        let mut mandate = mandate();
        mandate.revoke().expect("revoke");
        assert_eq!(
            mandate.activate().expect_err("terminal").kind(),
            ErrorKind::Conflict
        );
    }
}
