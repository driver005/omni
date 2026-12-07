//! Long-lived worker identity, its published prekey bundle, and bundle publication.

use std::time::Duration;

use contracts::PreKeyBundle;
use errors::{AppError, ErrorKind};
use signal::{IdentityKeyPair, OneTimePreKey, PreKeyBundleBuilder, SignedPreKey};

/// Number of times the worker tries to publish its public bundle before giving up.
const PUBLISH_ATTEMPTS: u32 = 10;

/// Delay between publication attempts.
const PUBLISH_BACKOFF: Duration = Duration::from_millis(200);

/// Signal identity owned by one worker process.
///
/// The worker keeps the private halves in memory and publishes only the typed
/// [`PreKeyBundle`], which carries public keys plus the signed-prekey signature.
pub struct WorkerIdentity {
    key_id: String,
    identity: IdentityKeyPair,
    signed_pre_key: SignedPreKey,
    one_time_pre_key: OneTimePreKey,
    bundle: PreKeyBundle,
}

impl WorkerIdentity {
    /// Generates a fresh identity, signed prekey, and one-time prekey for `key_id`.
    pub fn generate(key_id: impl Into<String>) -> Result<Self, AppError> {
        let key_id = key_id.into();
        let identity = IdentityKeyPair::generate();
        let signed_pre_key = SignedPreKey::generate(&identity, format!("spk-{key_id}"));
        let one_time_pre_key = OneTimePreKey::generate(format!("otpk-{key_id}"));
        let bundle = PreKeyBundleBuilder::new(&key_id)
            .identity(identity.public())
            .signed_pre_key(&signed_pre_key)
            .one_time_pre_key(&one_time_pre_key)
            .build()?;
        Ok(Self {
            key_id,
            identity,
            signed_pre_key,
            one_time_pre_key,
            bundle,
        })
    }

    /// Returns the routing key identifier the bundle is published under.
    #[must_use]
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// Returns the long-term identity, including the private halves.
    #[must_use]
    pub fn identity(&self) -> &IdentityKeyPair {
        &self.identity
    }

    /// Returns the signed prekey, including its secret.
    #[must_use]
    pub fn signed_pre_key(&self) -> &SignedPreKey {
        &self.signed_pre_key
    }

    /// Returns the one-time prekey, including its secret.
    #[must_use]
    pub fn one_time_pre_key(&self) -> &OneTimePreKey {
        &self.one_time_pre_key
    }

    /// Returns the public bundle published to the control plane.
    #[must_use]
    pub fn bundle(&self) -> &PreKeyBundle {
        &self.bundle
    }

    /// Publishes the public bundle with `PUT /v1/keys/{key_id}`.
    ///
    /// Retries transport and non-success responses up to [`PUBLISH_ATTEMPTS`] times,
    /// sleeping [`PUBLISH_BACKOFF`] between attempts.
    pub async fn publish(
        &self,
        http: &reqwest::Client,
        engine_url: &str,
        api_token: &str,
    ) -> Result<(), AppError> {
        let url = format!(
            "{}/v1/keys/{}",
            engine_url.trim_end_matches('/'),
            self.key_id
        );
        let mut last_error = String::new();
        for attempt in 0..PUBLISH_ATTEMPTS {
            let mut request = http.put(&url).json(self.bundle());
            if !api_token.is_empty() {
                request = request.bearer_auth(api_token);
            }
            match request.send().await {
                Ok(response) if response.status().is_success() => {
                    tracing::info!(key_id = %self.key_id, "published worker prekey bundle");
                    return Ok(());
                }
                Ok(response) => {
                    last_error = format!("HTTP {}", response.status());
                }
                Err(error) => {
                    last_error = error.to_string();
                }
            }
            if attempt + 1 < PUBLISH_ATTEMPTS {
                tokio::time::sleep(PUBLISH_BACKOFF).await;
            }
        }
        Err(AppError::request(
            ErrorKind::Unavailable,
            format!(
                "could not publish prekey bundle {}: {last_error}",
                self.key_id
            ),
        ))
    }
}

impl std::fmt::Debug for WorkerIdentity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorkerIdentity")
            .field("key_id", &self.key_id)
            .field("identity", &self.identity)
            .field("signed_pre_key", &self.signed_pre_key)
            .field("one_time_pre_key", &self.one_time_pre_key)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::WorkerIdentity;

    #[test]
    fn bundle_json_contains_no_private_material() {
        let identity = WorkerIdentity::generate("worker-1").expect("identity");
        let json = serde_json::to_string(identity.bundle()).expect("json");
        assert!(!json.contains(&identity.identity().dh_secret().to_base64()));
        assert!(!json.contains(&identity.identity().dh_secret().to_hex()));
        assert!(!json.contains(&identity.signed_pre_key().secret().to_base64()));
        assert!(!json.contains(&identity.one_time_pre_key().secret().to_base64()));
        let signing_secret: String = identity
            .identity()
            .signer()
            .secret_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert!(!json.contains(&signing_secret));
        assert!(!json.contains("secret"));
        assert!(json.contains(identity.bundle().identity_key.as_str()));
    }
}
