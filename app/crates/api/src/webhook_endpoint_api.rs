use std::sync::Arc;

use chrono::{DateTime, Utc};
use crypto::{Cipher, Ciphertext};
use database::{Database, SeaErrorMap};
use errors::AppError;
use interfaces::{Clock, IdGenerator};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::create_webhook_endpoint::CreateWebhookEndpoint;
use crate::webhook_endpoint_view::WebhookEndpointView;

/// Merchant webhook endpoint management.
///
/// URLs and signing secrets are sealed with AES-256-GCM before they reach the database; the relay
/// decrypts them with the same key. The secret is write-only: no response carries it.
pub struct WebhookEndpointApi {
    database: Database,
    cipher: Option<Arc<Cipher>>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
}

impl WebhookEndpointApi {
    /// Builds the service. `cipher` is absent when `APP_WEBHOOK_ENCRYPTION_KEY` is unset, in which
    /// case every operation fails with a configuration error.
    #[must_use]
    pub fn new(
        database: Database,
        cipher: Option<Arc<Cipher>>,
        ids: Arc<dyn IdGenerator>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            database,
            cipher,
            ids,
            clock,
        }
    }

    /// Registers an endpoint and returns its projection.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for invalid input, a configuration error without an encryption
    /// key, and a storage error when the insert fails.
    pub async fn create(
        &self,
        request: CreateWebhookEndpoint,
    ) -> Result<WebhookEndpointView, AppError> {
        request.validate()?;
        let cipher = self.cipher()?;
        let merchant_id = Uuid::parse_str(&request.merchant_id)
            .map_err(|_| AppError::bad_request("merchant_id must be a UUID"))?;
        let endpoint_id = Uuid::parse_str(&self.ids.next_id()).map_err(AppError::internal)?;
        let url = request.url.trim();
        let fingerprint = hex::encode(Sha256::digest(url.as_bytes()));
        let url_ciphertext = cipher
            .encrypt(url.as_bytes())
            .map_err(|error| AppError::Crypto(error.to_string()))?
            .to_base64();
        let secret_ciphertext = cipher
            .encrypt(request.secret.as_bytes())
            .map_err(|error| AppError::Crypto(error.to_string()))?
            .to_base64();
        let now = self.now()?;
        let stored_id = self
            .database
            .connection()
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                INSERT_ENDPOINT_SQL,
                [
                    endpoint_id.into(),
                    merchant_id.into(),
                    fingerprint.as_str().into(),
                    url_ciphertext.as_str().into(),
                    secret_ciphertext.as_str().into(),
                    request.event_types.clone().into(),
                ],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?
            .ok_or_else(|| AppError::not_found("row not found"))?
            .try_get::<Uuid>("", "id")
            .map_err(|error| SeaErrorMap.map(error))?;
        Ok(WebhookEndpointView {
            id: stored_id.to_string(),
            merchant_id: merchant_id.to_string(),
            url: url.to_owned(),
            event_types: request.event_types,
            status: STATUS_ACTIVE.to_owned(),
            created_at: now,
        })
    }

    /// Lists active endpoints, optionally scoped to one merchant.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a malformed merchant id and a storage error when the query
    /// fails.
    pub async fn list(
        &self,
        merchant_id: Option<&str>,
    ) -> Result<Vec<WebhookEndpointView>, AppError> {
        let cipher = self.cipher()?;
        let merchant = merchant_id
            .map(|value| {
                Uuid::parse_str(value)
                    .map_err(|_| AppError::bad_request("merchant_id must be a UUID"))
            })
            .transpose()?;
        let rows = self
            .database
            .connection()
            .query_all(Statement::from_sql_and_values(
                DbBackend::Postgres,
                SELECT_ENDPOINTS_SQL,
                [merchant.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        rows.into_iter()
            .map(|row| {
                let url_ciphertext: String = row
                    .try_get("", "url_ciphertext")
                    .map_err(|error| SeaErrorMap.map(error))?;
                let sealed = Ciphertext::from_base64(&url_ciphertext)?;
                let url = String::from_utf8(cipher.decrypt(&sealed)?)
                    .map_err(|error| AppError::Crypto(format!("url is not UTF-8: {error}")))?;
                Ok(WebhookEndpointView {
                    id: row
                        .try_get::<Uuid>("", "id")
                        .map_err(|error| SeaErrorMap.map(error))?
                        .to_string(),
                    merchant_id: row
                        .try_get::<Uuid>("", "merchant_id")
                        .map_err(|error| SeaErrorMap.map(error))?
                        .to_string(),
                    url,
                    event_types: row
                        .try_get("", "event_types")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    status: row
                        .try_get("", "status")
                        .map_err(|error| SeaErrorMap.map(error))?,
                    created_at: row
                        .try_get("", "created_at")
                        .map_err(|error| SeaErrorMap.map(error))?,
                })
            })
            .collect()
    }

    /// Disables an endpoint so the relay stops delivering to it.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a malformed id, not-found when no row matches, and a storage
    /// error when the update fails.
    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let endpoint_id = Uuid::parse_str(id)
            .map_err(|error| AppError::bad_request(format!("invalid endpoint id: {error}")))?;
        let result = self
            .database
            .connection()
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                DISABLE_ENDPOINT_SQL,
                [endpoint_id.into()],
            ))
            .await
            .map_err(|error| SeaErrorMap.map(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("webhook endpoint not found"));
        }
        Ok(())
    }

    fn cipher(&self) -> Result<&Cipher, AppError> {
        self.cipher.as_deref().ok_or_else(|| {
            AppError::Configuration(
                "APP_WEBHOOK_ENCRYPTION_KEY is required for webhook endpoint management".to_owned(),
            )
        })
    }

    fn now(&self) -> Result<DateTime<Utc>, AppError> {
        DateTime::from_timestamp_millis(self.clock.now_millis())
            .ok_or_else(|| AppError::internal("clock out of range"))
    }
}

const STATUS_ACTIVE: &str = "active";

const INSERT_ENDPOINT_SQL: &str = "\
INSERT INTO webhook_endpoints (
    id, merchant_id, endpoint_fingerprint, url_ciphertext, secret_ciphertext,
    api_version, event_types, status, description_ciphertext
) VALUES ($1, $2, $3, $4, $5, NULL, $6, 'active', NULL)
ON CONFLICT (merchant_id, endpoint_fingerprint) DO UPDATE
SET url_ciphertext = EXCLUDED.url_ciphertext,
    secret_ciphertext = EXCLUDED.secret_ciphertext,
    event_types = EXCLUDED.event_types,
    status = 'active',
    disabled_at = NULL,
    updated_at = now()
RETURNING id";

const SELECT_ENDPOINTS_SQL: &str = "\
SELECT id, merchant_id, url_ciphertext, event_types, status, created_at
FROM webhook_endpoints
WHERE status = 'active' AND ($1::uuid IS NULL OR merchant_id = $1)
ORDER BY created_at DESC";

const DISABLE_ENDPOINT_SQL: &str = "\
UPDATE webhook_endpoints
SET status = 'disabled', disabled_at = now(), updated_at = now()
WHERE id = $1 AND status <> 'disabled'";

#[cfg(test)]
mod tests {
    use super::{DISABLE_ENDPOINT_SQL, INSERT_ENDPOINT_SQL, SELECT_ENDPOINTS_SQL};

    #[test]
    fn insert_stores_only_ciphertext_for_secrets() {
        assert!(INSERT_ENDPOINT_SQL.contains("url_ciphertext"));
        assert!(INSERT_ENDPOINT_SQL.contains("secret_ciphertext"));
        assert!(!INSERT_ENDPOINT_SQL.contains(" url,"));
        assert!(!INSERT_ENDPOINT_SQL.contains(" secret,"));
        assert!(INSERT_ENDPOINT_SQL.contains("ON CONFLICT (merchant_id, endpoint_fingerprint)"));
    }

    #[test]
    fn list_projects_no_secret() {
        assert!(SELECT_ENDPOINTS_SQL.contains("url_ciphertext"));
        assert!(!SELECT_ENDPOINTS_SQL.contains("secret_ciphertext"));
        assert!(SELECT_ENDPOINTS_SQL.contains("status = 'active'"));
    }

    #[test]
    fn delete_is_a_soft_disable() {
        assert!(DISABLE_ENDPOINT_SQL.contains("status = 'disabled'"));
        assert!(DISABLE_ENDPOINT_SQL.contains("disabled_at = now()"));
        assert!(!DISABLE_ENDPOINT_SQL.contains("DELETE FROM"));
    }
}
