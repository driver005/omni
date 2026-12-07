use async_trait::async_trait;
use contracts::PreKeyBundle;
use errors::AppError;

/// Server-side prekey lifecycle port.
///
/// A store publishes bundles, hands them to initiators, tracks single-use one-time prekeys,
/// and records signed-prekey rotation time. One-time prekey consumption must be atomic:
/// exactly one caller may observe `true` for a given bundle.
#[async_trait]
pub trait PreKeyStore: Send + Sync {
    /// Publishes (or replaces) a bundle keyed by its `key_id`.
    async fn publish(&self, bundle: PreKeyBundle) -> Result<(), AppError>;

    /// Returns the bundle for `key_id`, omitting a one-time prekey that was consumed.
    async fn take_bundle(&self, key_id: &str) -> Result<Option<PreKeyBundle>, AppError>;

    /// Atomically consumes the one-time prekey for `key_id`.
    ///
    /// Returns `true` only for the first successful consumption; missing bundles, bundles
    /// without a one-time prekey, and repeat calls return `false`.
    async fn consume_one_time(&self, key_id: &str) -> Result<bool, AppError>;

    /// Records that signed prekeys were rotated at Unix time `now`.
    async fn rotate_signed_prekey(&self, now: i64) -> Result<(), AppError>;
}
