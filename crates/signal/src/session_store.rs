use async_trait::async_trait;
use errors::AppError;

use crate::stored_session::StoredSession;

/// Persistence port for per-contact ratchet state, keyed by recipient key id.
///
/// Backends implement the blob primitives and choose their own at-rest representation.
/// [`MemorySessionStore`](crate::MemorySessionStore) keeps plaintext JSON in memory;
/// [`EncryptedSessionStore`](crate::EncryptedSessionStore) wraps any implementation and seals
/// the serialized session before it reaches the backend.
#[async_trait]
pub trait SessionStore: Send + Sync {
    /// Loads the raw serialized session record for `recipient_key_id`, if any.
    async fn load_blob(&self, recipient_key_id: &str) -> Result<Option<String>, AppError>;

    /// Stores (or replaces) the raw serialized session record for `recipient_key_id`.
    async fn save_blob(&self, recipient_key_id: &str, blob: String) -> Result<(), AppError>;

    /// Removes the record for `recipient_key_id`.
    async fn remove_blob(&self, recipient_key_id: &str) -> Result<(), AppError>;

    /// Loads and deserializes the session for `recipient_key_id`, if any.
    async fn load(&self, recipient_key_id: &str) -> Result<Option<StoredSession>, AppError> {
        let Some(blob) = self.load_blob(recipient_key_id).await? else {
            return Ok(None);
        };
        let session = serde_json::from_str(&blob)
            .map_err(|error| AppError::Storage(format!("invalid stored session: {error}")))?;
        Ok(Some(session))
    }

    /// Serializes and stores the session for `recipient_key_id`.
    async fn save(&self, recipient_key_id: &str, session: StoredSession) -> Result<(), AppError> {
        let blob = serde_json::to_string(&session)
            .map_err(|error| AppError::Storage(format!("cannot serialize session: {error}")))?;
        self.save_blob(recipient_key_id, blob).await
    }

    /// Removes the session for `recipient_key_id`.
    async fn remove(&self, recipient_key_id: &str) -> Result<(), AppError> {
        self.remove_blob(recipient_key_id).await
    }
}
