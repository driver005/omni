use std::sync::Arc;

use contracts::PreKeyBundle;
use database::KeyStore;
use errors::AppError;

/// Public prekey directory surface. Holds no private material.
pub struct KeyApi {
    keys: Arc<dyn KeyStore>,
}

impl KeyApi {
    /// Builds the surface over a key store.
    #[must_use]
    pub fn new(keys: Arc<dyn KeyStore>) -> Self {
        Self { keys }
    }

    /// Publishes or replaces a public bundle.
    pub async fn put(&self, bundle: PreKeyBundle) -> Result<(), AppError> {
        if bundle.key_id.trim().is_empty() {
            return Err(AppError::bad_request("key_id is required"));
        }
        if bundle.identity_key.is_empty()
            || bundle.signed_prekey.is_empty()
            || bundle.prekey_signature.is_empty()
        {
            return Err(AppError::bad_request(
                "identity_key, signed_prekey and prekey_signature are required",
            ));
        }
        self.keys.upsert_bundle(&bundle).await
    }

    /// Fetches one bundle by key id.
    pub async fn get(&self, key_id: &str) -> Result<PreKeyBundle, AppError> {
        self.keys.bundle_for(key_id).await
    }

    /// Consumes a one-time prekey after a session is established.
    pub async fn consume_one_time(&self, key_id: &str) -> Result<bool, AppError> {
        self.keys.delete_one_time_prekey(key_id).await
    }
}
