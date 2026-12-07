use std::collections::HashMap;
use std::sync::RwLock;

use async_trait::async_trait;
use errors::AppError;

use crate::session_store::SessionStore;

/// In-memory [`SessionStore`] keyed by recipient key id.
///
/// # Plaintext warning
///
/// This store keeps the serialized session state as **plaintext JSON in memory**, including
/// root keys, chain keys, and ratchet secrets. It is intended for tests and single-process
/// clients. Wrap it in [`EncryptedSessionStore`](crate::EncryptedSessionStore) before using it
/// as an at-rest backend.
#[derive(Debug, Default)]
pub struct MemorySessionStore {
    sessions: RwLock<HashMap<String, String>>,
}

impl MemorySessionStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns how many sessions are stored.
    pub fn len(&self) -> Result<usize, AppError> {
        let sessions = self
            .sessions
            .read()
            .map_err(|_| AppError::Storage("session store lock poisoned".to_owned()))?;
        Ok(sessions.len())
    }

    /// Returns whether the store is empty.
    pub fn is_empty(&self) -> Result<bool, AppError> {
        Ok(self.len()? == 0)
    }
}

#[async_trait]
impl SessionStore for MemorySessionStore {
    async fn load_blob(&self, recipient_key_id: &str) -> Result<Option<String>, AppError> {
        let sessions = self
            .sessions
            .read()
            .map_err(|_| AppError::Storage("session store lock poisoned".to_owned()))?;
        Ok(sessions.get(recipient_key_id).cloned())
    }

    async fn save_blob(&self, recipient_key_id: &str, blob: String) -> Result<(), AppError> {
        let mut sessions = self
            .sessions
            .write()
            .map_err(|_| AppError::Storage("session store lock poisoned".to_owned()))?;
        sessions.insert(recipient_key_id.to_owned(), blob);
        Ok(())
    }

    async fn remove_blob(&self, recipient_key_id: &str) -> Result<(), AppError> {
        let mut sessions = self
            .sessions
            .write()
            .map_err(|_| AppError::Storage("session store lock poisoned".to_owned()))?;
        sessions.remove(recipient_key_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::MemorySessionStore;
    use crate::identity_key_pair::IdentityKeyPair;
    use crate::root_key::RootKey;
    use crate::session_store::SessionStore;
    use crate::signed_pre_key::SignedPreKey;
    use crate::stored_session_builder::StoredSessionBuilder;

    #[tokio::test]
    async fn saves_loads_and_removes() {
        let store = MemorySessionStore::new();
        assert!(store.is_empty().expect("empty"));
        let prekey = SignedPreKey::generate(&IdentityKeyPair::generate(), "spk");
        let session = StoredSessionBuilder::new("s")
            .remote_ratchet(prekey.public())
            .initiator(&RootKey::new([2_u8; 32]))
            .expect("session");
        store.save("bob", session).await.expect("save");
        assert_eq!(store.len().expect("len"), 1);
        let loaded = store.load("bob").await.expect("load").expect("present");
        assert_eq!(loaded.session_id(), "s");
        assert!(store.load("carol").await.expect("load").is_none());
        let blob = store.load_blob("bob").await.expect("blob").expect("raw");
        assert!(blob.contains("session_id"));
        store.remove("bob").await.expect("remove");
        assert!(store.load("bob").await.expect("load").is_none());
        store.remove("bob").await.expect("remove is idempotent");
    }
}
