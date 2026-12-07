use async_trait::async_trait;
use contracts::PreKeyBundle;
use errors::AppError;

/// Port for public prekey material.
#[async_trait]
pub trait KeyStore: Send + Sync {
    /// Inserts or replaces the bundle for `bundle.key_id`.
    async fn upsert_bundle(&self, bundle: &PreKeyBundle) -> Result<(), AppError>;

    /// Loads one bundle, failing with not-found when unknown.
    async fn bundle_for(&self, key_id: &str) -> Result<PreKeyBundle, AppError>;

    /// Clears the one-time prekey after it is consumed.
    async fn delete_one_time_prekey(&self, key_id: &str) -> Result<bool, AppError>;
}

#[cfg(test)]
mod tests {
    use super::KeyStore;

    #[test]
    fn trait_is_object_safe_for_injection() {
        fn accepts(_: &dyn KeyStore) {}
        let _ = accepts;
    }
}
