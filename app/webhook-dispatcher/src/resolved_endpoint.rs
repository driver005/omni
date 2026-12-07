use errors::AppError;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, QueryResult, Statement};
use uuid::Uuid;

use crate::endpoint::Endpoint;

/// Endpoint resolved for one event, together with the merchant that owns it.
///
/// The merchant id is required for the delivery log, so an event whose aggregate cannot be mapped
/// to a merchant is skipped rather than delivered anonymously.
#[derive(Debug, Clone)]
pub struct ResolvedEndpoint {
    merchant_id: Uuid,
    endpoint: Endpoint,
}

impl ResolvedEndpoint {
    /// Builds a resolved endpoint.
    #[must_use]
    pub fn new(merchant_id: Uuid, endpoint: Endpoint) -> Self {
        Self {
            merchant_id,
            endpoint,
        }
    }

    /// Merchant that receives the event.
    #[must_use]
    pub fn merchant_id(&self) -> Uuid {
        self.merchant_id
    }

    /// Delivery target.
    #[must_use]
    pub fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    /// Resolves the endpoint for `topic` and `payload`.
    ///
    /// A stored active endpoint wins; otherwise the configured fallback is used. The URL and
    /// secret of a stored endpoint are ciphertext, so they are only usable when a decryption key is
    /// configured.
    ///
    /// # Errors
    ///
    /// Returns a storage error when a lookup fails and a crypto error when a stored ciphertext
    /// cannot be decrypted with the configured key.
    pub async fn resolve(
        connection: &DatabaseConnection,
        cipher: Option<&crypto::Cipher>,
        fallback: Option<&Endpoint>,
        topic: &str,
        payload: &serde_json::Value,
    ) -> Result<Option<Self>, AppError> {
        let Some(merchant_id) = Self::merchant_for(connection, topic, payload).await? else {
            return Ok(None);
        };
        if let Some(cipher) = cipher
            && let Some(endpoint) = Self::stored(connection, cipher, merchant_id, topic).await?
        {
            return Ok(Some(Self::new(merchant_id, endpoint)));
        }
        Ok(fallback
            .cloned()
            .map(|endpoint| Self::new(merchant_id, endpoint)))
    }

    async fn merchant_for(
        connection: &DatabaseConnection,
        topic: &str,
        payload: &serde_json::Value,
    ) -> Result<Option<Uuid>, AppError> {
        let (sql, key) = if topic.starts_with("refund.") {
            (REFUND_MERCHANT_SQL, "refund_id")
        } else {
            (PAYMENT_MERCHANT_SQL, "payment_id")
        };
        let Some(aggregate_id) = payload
            .get(key)
            .and_then(serde_json::Value::as_str)
            .and_then(|value| Uuid::parse_str(value).ok())
        else {
            return Ok(None);
        };
        connection
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                sql,
                [aggregate_id.into()],
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?
            .map(|row| {
                row.try_get::<Uuid>("", "merchant_id")
                    .map_err(|error| AppError::Storage(error.to_string()))
            })
            .transpose()
    }

    async fn stored(
        connection: &DatabaseConnection,
        cipher: &crypto::Cipher,
        merchant_id: Uuid,
        topic: &str,
    ) -> Result<Option<Endpoint>, AppError> {
        let row = connection
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                STORED_ENDPOINT_SQL,
                [merchant_id.into(), topic.into()],
            ))
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;
        let Some(row) = row else {
            return Ok(None);
        };
        let id: Uuid = Self::column::<Uuid>(&row, "id")?;
        let url_ciphertext: String = Self::column(&row, "url_ciphertext")?;
        let secret_ciphertext: String = Self::column(&row, "secret_ciphertext")?;
        let url = Self::decrypt(cipher, &url_ciphertext)?;
        let secret = Self::decrypt(cipher, &secret_ciphertext)?;
        Ok(Some(Endpoint::new(Some(id), url, secret)))
    }

    fn column<T>(row: &QueryResult, name: &str) -> Result<T, AppError>
    where
        T: sea_orm::TryGetable,
    {
        row.try_get("", name)
            .map_err(|error| AppError::Storage(error.to_string()))
    }

    fn decrypt(cipher: &crypto::Cipher, sealed: &str) -> Result<String, AppError> {
        let sealed = crypto::Ciphertext::from_base64(sealed)?;
        let plaintext = cipher.decrypt(&sealed)?;
        String::from_utf8(plaintext)
            .map_err(|error| AppError::Crypto(format!("endpoint is not UTF-8: {error}")))
    }
}

const PAYMENT_MERCHANT_SQL: &str = "SELECT merchant_id FROM payment_intents WHERE id = $1";
const REFUND_MERCHANT_SQL: &str = "SELECT merchant_id FROM refunds WHERE id = $1";

const STORED_ENDPOINT_SQL: &str = "\
SELECT id, url_ciphertext, secret_ciphertext
FROM webhook_endpoints
WHERE merchant_id = $1
  AND status = 'active'
  AND (event_types = '{}' OR $2 = ANY(event_types))
ORDER BY created_at
LIMIT 1";
