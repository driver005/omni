use database::{Database, SeaErrorMap};
use errors::AppError;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use uuid::Uuid;

use crate::mandate_view::MandateView;

/// Mandates: read one and revoke it.
///
/// Revocation is a local lifecycle transition; a connector round trip is not required to stop
/// future charges because the routing layer refuses revoked mandates.
pub struct MandateApi {
    database: Database,
}

impl MandateApi {
    /// Builds the service.
    #[must_use]
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    /// Loads one mandate.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a malformed id and not-found when no row matches.
    pub async fn get(&self, id: &str) -> Result<MandateView, AppError> {
        let mandate_id = Uuid::parse_str(id)
            .map_err(|error| AppError::bad_request(format!("invalid mandate id: {error}")))?;
        self.load(mandate_id).await
    }

    /// Revokes a mandate, returning the updated projection.
    ///
    /// Revoking an already revoked mandate is a no-op success so a retried request is safe.
    ///
    /// # Errors
    ///
    /// Returns not-found for an unknown mandate and a conflict when the mandate is expired.
    pub async fn revoke(&self, id: &str) -> Result<MandateView, AppError> {
        let mandate_id = Uuid::parse_str(id)
            .map_err(|error| AppError::bad_request(format!("invalid mandate id: {error}")))?;
        let updated = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                REVOKE_SQL,
                [mandate_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        if updated.is_none() {
            let current = self.load(mandate_id).await?;
            if current.status != STATUS_REVOKED {
                return Err(AppError::conflict(format!(
                    "cannot revoke a mandate in status {}",
                    current.status
                )));
            }
        }
        self.load(mandate_id).await
    }

    async fn load(&self, mandate_id: Uuid) -> Result<MandateView, AppError> {
        let row = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SELECT_MANDATE_SQL,
                [mandate_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        let Some(row) = row else {
            return Err(AppError::not_found("mandate not found"));
        };
        Ok(MandateView {
            id: row
                .try_get::<Uuid>("", "id")
                .map_err(|error| SeaErrorMap.map(error))?
                .to_string(),
            merchant_id: row
                .try_get::<Uuid>("", "merchant_id")
                .map_err(|error| SeaErrorMap.map(error))?
                .to_string(),
            customer_id: row
                .try_get::<Uuid>("", "customer_id")
                .map_err(|error| SeaErrorMap.map(error))?
                .to_string(),
            connector: row
                .try_get("", "connector")
                .map_err(|error| SeaErrorMap.map(error))?,
            status: row
                .try_get("", "status")
                .map_err(|error| SeaErrorMap.map(error))?,
            mandate_type: row
                .try_get("", "mandate_type")
                .map_err(|error| SeaErrorMap.map(error))?,
            created_at: row
                .try_get("", "created_at")
                .map_err(|error| SeaErrorMap.map(error))?,
            updated_at: row
                .try_get("", "updated_at")
                .map_err(|error| SeaErrorMap.map(error))?,
            revoked_at: row
                .try_get("", "revoked_at")
                .map_err(|error| SeaErrorMap.map(error))?,
        })
    }
}

const STATUS_REVOKED: &str = "revoked";

const SELECT_MANDATE_SQL: &str = "\
SELECT id, merchant_id, customer_id, connector, status, mandate_type,
       created_at, updated_at, revoked_at
FROM mandates
WHERE id = $1";

const REVOKE_SQL: &str = "\
UPDATE mandates
SET status = 'revoked', revoked_at = now(), updated_at = now()
WHERE id = $1 AND status IN ('pending', 'active', 'paused')
RETURNING id";

#[cfg(test)]
mod tests {
    use super::{REVOKE_SQL, SELECT_MANDATE_SQL};

    #[test]
    fn revoke_is_limited_to_revocable_states() {
        assert!(REVOKE_SQL.contains("status = 'revoked'"));
        assert!(REVOKE_SQL.contains("revoked_at = now()"));
        assert!(REVOKE_SQL.contains("status IN ('pending', 'active', 'paused')"));
        assert!(!REVOKE_SQL.contains("DELETE FROM"));
    }

    #[test]
    fn projection_never_selects_ciphertext() {
        for forbidden in [
            "amount_ciphertext",
            "max_amount_ciphertext",
            "currency_ciphertext",
            "details_ciphertext",
        ] {
            assert!(!SELECT_MANDATE_SQL.contains(forbidden), "leaks {forbidden}");
        }
    }
}
