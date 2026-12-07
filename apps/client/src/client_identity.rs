use contracts::PreKeyBundle;
use errors::AppError;
use signal::{IdentityKeyPair, OneTimePreKey, PreKeyBundleBuilder, SignedPreKey};

use crate::http_transport::HttpTransport;

/// Client key material: identity, signed prekey, one-time prekey, and the public bundle.
///
/// Only [`Self::bundle`] ever leaves the process.
#[derive(Debug)]
pub struct ClientIdentity {
    key_id: String,
    identity: IdentityKeyPair,
    signed_pre_key: SignedPreKey,
    one_time_pre_key: OneTimePreKey,
    bundle: PreKeyBundle,
}

impl ClientIdentity {
    /// Generates fresh key material for `key_id`.
    pub fn generate(key_id: impl Into<String>) -> Result<Self, AppError> {
        let key_id = key_id.into();
        let identity = IdentityKeyPair::generate();
        let signed_pre_key = SignedPreKey::generate(&identity, format!("spk-{key_id}"));
        let one_time_pre_key = OneTimePreKey::generate(format!("otpk-{key_id}"));
        let bundle = PreKeyBundleBuilder::new(key_id.clone())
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

    /// Publishes the public bundle so workers can encrypt results to this client.
    pub async fn publish(&self, transport: &HttpTransport) -> Result<(), AppError> {
        transport
            .put_json(&format!("/v1/keys/{}", self.key_id), &self.bundle)
            .await
    }

    /// Client key id used on the control plane.
    #[must_use]
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// Private identity.
    #[must_use]
    pub fn identity(&self) -> &IdentityKeyPair {
        &self.identity
    }

    /// Signed prekey advertised in the bundle.
    #[must_use]
    pub fn signed_pre_key(&self) -> &SignedPreKey {
        &self.signed_pre_key
    }

    /// One-time prekey advertised in the bundle.
    #[must_use]
    pub fn one_time_pre_key(&self) -> &OneTimePreKey {
        &self.one_time_pre_key
    }

    /// Public bundle.
    #[must_use]
    pub fn bundle(&self) -> &PreKeyBundle {
        &self.bundle
    }
}
