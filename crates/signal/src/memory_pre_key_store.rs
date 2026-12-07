use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};

use async_trait::async_trait;
use contracts::PreKeyBundle;
use errors::AppError;
use tokio::sync::Mutex;

use crate::pre_key_store::PreKeyStore;
use crate::published_pre_key::PublishedPreKey;

/// In-memory [`PreKeyStore`] with atomic one-time prekey consumption.
///
/// All bundle mutations take one async mutex, so concurrent consumers cannot both win a
/// one-time prekey. Rotation time is kept in an atomic and starts unset (`0` sentinel).
#[derive(Debug, Default)]
pub struct MemoryPreKeyStore {
    bundles: Mutex<HashMap<String, PublishedPreKey>>,
    rotated_at: AtomicI64,
}

impl MemoryPreKeyStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bundles: Mutex::new(HashMap::new()),
            rotated_at: AtomicI64::new(0),
        }
    }

    /// Returns how many bundles are published.
    pub async fn len(&self) -> usize {
        self.bundles.lock().await.len()
    }

    /// Returns whether no bundles are published.
    pub async fn is_empty(&self) -> bool {
        self.bundles.lock().await.is_empty()
    }

    /// Returns whether `key_id` still has an unconsumed one-time prekey.
    pub async fn has_one_time_prekey(&self, key_id: &str) -> bool {
        self.bundles
            .lock()
            .await
            .get(key_id)
            .is_some_and(PublishedPreKey::has_one_time)
    }

    /// Returns the last signed-prekey rotation time, if one was recorded.
    #[must_use]
    pub fn last_rotation(&self) -> Option<i64> {
        match self.rotated_at.load(Ordering::SeqCst) {
            0 => None,
            value => Some(value),
        }
    }
}

#[async_trait]
impl PreKeyStore for MemoryPreKeyStore {
    async fn publish(&self, bundle: PreKeyBundle) -> Result<(), AppError> {
        if bundle.key_id.is_empty() {
            return Err(AppError::Crypto(
                "prekey bundle requires a key_id".to_owned(),
            ));
        }
        self.bundles
            .lock()
            .await
            .insert(bundle.key_id.clone(), PublishedPreKey::new(bundle));
        Ok(())
    }

    async fn take_bundle(&self, key_id: &str) -> Result<Option<PreKeyBundle>, AppError> {
        let bundles = self.bundles.lock().await;
        Ok(bundles
            .get(key_id)
            .map(crate::published_pre_key::PublishedPreKey::take_bundle))
    }

    async fn consume_one_time(&self, key_id: &str) -> Result<bool, AppError> {
        let mut bundles = self.bundles.lock().await;
        match bundles.get_mut(key_id) {
            Some(entry) => Ok(entry.consume_one_time()),
            None => Ok(false),
        }
    }

    async fn rotate_signed_prekey(&self, now: i64) -> Result<(), AppError> {
        self.rotated_at.store(now, Ordering::SeqCst);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::MemoryPreKeyStore;
    use crate::identity_key_pair::IdentityKeyPair;
    use crate::one_time_pre_key::OneTimePreKey;
    use crate::pre_key_bundle_builder::PreKeyBundleBuilder;
    use crate::pre_key_store::PreKeyStore;
    use crate::signed_pre_key::SignedPreKey;
    use std::sync::Arc;

    fn sample_bundle(key_id: &str, one_time: bool) -> contracts::PreKeyBundle {
        let identity = IdentityKeyPair::generate();
        let signed = SignedPreKey::generate(&identity, "spk");
        let builder = PreKeyBundleBuilder::new(key_id)
            .identity(identity.public())
            .signed_pre_key(&signed);
        if one_time {
            let prekey = OneTimePreKey::generate("otpk");
            builder.one_time_pre_key(&prekey).build().expect("bundle")
        } else {
            builder.build().expect("bundle")
        }
    }

    #[tokio::test]
    async fn one_time_prekey_is_consumed_once() {
        let store = MemoryPreKeyStore::new();
        assert!(store.is_empty().await);
        store
            .publish(sample_bundle("bob", true))
            .await
            .expect("publish");
        assert_eq!(store.len().await, 1);
        assert!(store.has_one_time_prekey("bob").await);

        let first = store
            .take_bundle("bob")
            .await
            .expect("take")
            .expect("present");
        assert!(first.one_time_prekey.is_some());
        assert!(store.consume_one_time("bob").await.expect("consume"));
        assert!(!store.consume_one_time("bob").await.expect("second consume"));
        assert!(!store.has_one_time_prekey("bob").await);

        let second = store
            .take_bundle("bob")
            .await
            .expect("take")
            .expect("present");
        assert!(second.one_time_prekey.is_none());
        assert_eq!(second.identity_key, first.identity_key);
    }

    #[tokio::test]
    async fn missing_bundle_and_missing_one_time_are_false() {
        let store = MemoryPreKeyStore::new();
        assert!(store.take_bundle("ghost").await.expect("take").is_none());
        assert!(!store.consume_one_time("ghost").await.expect("consume"));

        store
            .publish(sample_bundle("bob", false))
            .await
            .expect("publish");
        assert!(!store.consume_one_time("bob").await.expect("consume"));
        assert!(!store.has_one_time_prekey("bob").await);
        assert!(store.take_bundle("bob").await.expect("take").is_some());
    }

    #[tokio::test]
    async fn concurrent_consume_has_a_single_winner() {
        let store = Arc::new(MemoryPreKeyStore::new());
        store
            .publish(sample_bundle("bob", true))
            .await
            .expect("publish");
        let left = {
            let store = Arc::clone(&store);
            tokio::spawn(async move { store.consume_one_time("bob").await })
        };
        let right = {
            let store = Arc::clone(&store);
            tokio::spawn(async move { store.consume_one_time("bob").await })
        };
        let left = left.await.expect("join left").expect("left result");
        let right = right.await.expect("join right").expect("right result");
        assert!(left ^ right, "exactly one consumer must win");
        assert!(!store.consume_one_time("bob").await.expect("after"));
    }

    #[tokio::test]
    async fn rotation_timestamp_updates() {
        let store = MemoryPreKeyStore::new();
        assert_eq!(store.last_rotation(), None);
        store
            .rotate_signed_prekey(1_700_000_000)
            .await
            .expect("rotate");
        assert_eq!(store.last_rotation(), Some(1_700_000_000));
        store
            .rotate_signed_prekey(1_700_000_600)
            .await
            .expect("rotate");
        assert_eq!(store.last_rotation(), Some(1_700_000_600));
    }
}
