use async_trait::async_trait;
use crypto::{Cipher, Ciphertext};
use errors::AppError;
use utils::Base64Codec;

use crate::session_store::SessionStore;
use crate::storage_key::StorageKey;
use crate::stored_session::StoredSession;

/// [`SessionStore`] decorator that seals serialized sessions with AES-256-GCM.
///
/// The wrapped backend only ever sees `base64(version || nonce || ciphertext)`. The recipient
/// key id is authenticated as associated data, so a blob cannot be moved to another contact
/// and any bit flip fails closed on read. This lifts the plaintext warning documented on
/// [`crate::MemorySessionStore`]: only sealed blobs reach the backend.
pub struct EncryptedSessionStore<S: SessionStore> {
    inner: S,
    cipher: Cipher,
}

impl<S: SessionStore> EncryptedSessionStore<S> {
    /// Version written into sealed blobs; unknown versions are rejected on read.
    pub const VERSION: u8 = 1;

    /// Wraps `inner`, encrypting with `key`.
    pub fn new(inner: S, key: &StorageKey) -> Self {
        Self {
            inner,
            cipher: Cipher::new(key.secret()),
        }
    }

    /// Returns the wrapped store.
    #[must_use]
    pub fn inner(&self) -> &S {
        &self.inner
    }

    fn seal(&self, recipient_key_id: &str, session: &StoredSession) -> Result<String, AppError> {
        let plaintext = serde_json::to_vec(session)
            .map_err(|error| AppError::Storage(format!("cannot serialize session: {error}")))?;
        let sealed = self
            .cipher
            .encrypt_with_aad(&plaintext, recipient_key_id.as_bytes())?;
        let mut blob = Vec::with_capacity(1 + Ciphertext::NONCE_LENGTH + sealed.data().len());
        blob.push(Self::VERSION);
        blob.extend_from_slice(sealed.nonce());
        blob.extend_from_slice(sealed.data());
        Ok(Base64Codec.encode(&blob))
    }

    fn open(&self, recipient_key_id: &str, blob: &str) -> Result<StoredSession, AppError> {
        let bytes = Base64Codec
            .decode(blob)
            .map_err(|error| AppError::Crypto(format!("invalid session blob base64: {error}")))?;
        let header_length = 1 + Ciphertext::NONCE_LENGTH;
        if bytes.len() <= header_length {
            return Err(AppError::Crypto("session blob is truncated".to_owned()));
        }
        if bytes[0] != Self::VERSION {
            return Err(AppError::Crypto(format!(
                "unsupported session blob version {}",
                bytes[0]
            )));
        }
        let nonce: [u8; 12] = bytes[1..header_length]
            .try_into()
            .map_err(|_| AppError::Crypto("invalid session blob nonce".to_owned()))?;
        let sealed = Ciphertext::new(nonce, bytes[header_length..].to_vec());
        let plaintext = self
            .cipher
            .decrypt_with_aad(&sealed, recipient_key_id.as_bytes())?;
        serde_json::from_slice(&plaintext)
            .map_err(|error| AppError::Crypto(format!("invalid session payload: {error}")))
    }
}

#[async_trait]
impl<S: SessionStore> SessionStore for EncryptedSessionStore<S> {
    async fn load_blob(&self, recipient_key_id: &str) -> Result<Option<String>, AppError> {
        self.inner.load_blob(recipient_key_id).await
    }

    async fn save_blob(&self, recipient_key_id: &str, blob: String) -> Result<(), AppError> {
        self.inner.save_blob(recipient_key_id, blob).await
    }

    async fn remove_blob(&self, recipient_key_id: &str) -> Result<(), AppError> {
        self.inner.remove_blob(recipient_key_id).await
    }

    async fn load(&self, recipient_key_id: &str) -> Result<Option<StoredSession>, AppError> {
        match self.inner.load_blob(recipient_key_id).await? {
            Some(blob) => Ok(Some(self.open(recipient_key_id, &blob)?)),
            None => Ok(None),
        }
    }

    async fn save(&self, recipient_key_id: &str, session: StoredSession) -> Result<(), AppError> {
        let blob = self.seal(recipient_key_id, &session)?;
        self.inner.save_blob(recipient_key_id, blob).await
    }
}

#[cfg(test)]
mod tests {
    use super::EncryptedSessionStore;
    use crate::identity_key_pair::IdentityKeyPair;
    use crate::memory_session_store::MemorySessionStore;
    use crate::root_key::RootKey;
    use crate::session_store::SessionStore;
    use crate::signed_pre_key::SignedPreKey;
    use crate::storage_key::StorageKey;
    use crate::stored_session_builder::StoredSessionBuilder;

    fn sample_session() -> crate::stored_session::StoredSession {
        let prekey = SignedPreKey::generate(&IdentityKeyPair::generate(), "spk");
        StoredSessionBuilder::new("session-1")
            .remote_ratchet(prekey.public())
            .initiator(&RootKey::new([8_u8; 32]))
            .expect("session")
    }

    #[tokio::test]
    async fn encrypted_store_roundtrip() {
        let store = EncryptedSessionStore::new(MemorySessionStore::new(), &StorageKey::generate());
        assert!(store.load("bob").await.expect("empty load").is_none());
        store.save("bob", sample_session()).await.expect("save");
        let loaded = store.load("bob").await.expect("load").expect("present");
        assert_eq!(loaded.session_id(), "session-1");
        assert_eq!(loaded.send_counter(), 0);
        let blob = store.inner().load_blob("bob").await.expect("blob");
        let blob = blob.expect("stored");
        assert!(!blob.contains("session_id"));
        assert!(!blob.contains("root_key"));
        store.remove("bob").await.expect("remove");
        assert!(store.load("bob").await.expect("load").is_none());
    }

    #[tokio::test]
    async fn encrypted_store_rejects_wrong_key() {
        let key = StorageKey::generate();
        let store = EncryptedSessionStore::new(MemorySessionStore::new(), &key);
        store.save("bob", sample_session()).await.expect("save");
        let blob = store.load_blob("bob").await.expect("blob").expect("stored");

        let other = EncryptedSessionStore::new(MemorySessionStore::new(), &StorageKey::generate());
        other.save_blob("bob", blob).await.expect("raw save");
        assert!(other.load("bob").await.is_err());
    }

    #[tokio::test]
    async fn encrypted_store_rejects_tamper() {
        let key = StorageKey::generate();
        let store = EncryptedSessionStore::new(MemorySessionStore::new(), &key);
        store.save("bob", sample_session()).await.expect("save");
        let blob = store.load_blob("bob").await.expect("blob").expect("stored");
        let mut bytes = utils::Base64Codec.decode(&blob).expect("base64");
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;

        let tampered = EncryptedSessionStore::new(MemorySessionStore::new(), &key);
        tampered
            .save_blob("bob", utils::Base64Codec.encode(&bytes))
            .await
            .expect("raw save");
        assert!(tampered.load("bob").await.is_err());

        let mut header = utils::Base64Codec.decode(&blob).expect("base64 header");
        header[0] = 9;
        let tampered_version = EncryptedSessionStore::new(MemorySessionStore::new(), &key);
        tampered_version
            .save_blob("bob", utils::Base64Codec.encode(&header))
            .await
            .expect("raw save");
        assert!(tampered_version.load("bob").await.is_err());
    }
}
