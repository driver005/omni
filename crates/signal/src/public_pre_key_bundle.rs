use contracts::PreKeyBundle;
use crypto::{PublicKey, Signature};
use errors::AppError;

use crate::pre_key_signing::PreKeySigning;
use crate::public_identity::PublicIdentity;

/// Typed public view of [`PreKeyBundle`], with parsed keys instead of base64 strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicPreKeyBundle {
    key_id: String,
    identity: PublicIdentity,
    signed_pre_key: PublicKey,
    signature: Signature,
    one_time_pre_key: Option<PublicKey>,
}

impl PublicPreKeyBundle {
    /// Parses the transport contract into typed public material.
    pub fn from_contract(bundle: &PreKeyBundle) -> Result<Self, AppError> {
        let identity = PublicIdentity::decode(&bundle.identity_key)?;
        let signed_pre_key = PublicKey::from_base64(&bundle.signed_prekey)?;
        let signature = Signature::from_base64(&bundle.prekey_signature)?;
        let one_time_pre_key = match &bundle.one_time_prekey {
            Some(text) => Some(PublicKey::from_base64(text)?),
            None => None,
        };
        Ok(Self {
            key_id: bundle.key_id.clone(),
            identity,
            signed_pre_key,
            signature,
            one_time_pre_key,
        })
    }

    /// Renders this bundle back into the transport contract.
    #[must_use]
    pub fn to_contract(&self) -> PreKeyBundle {
        PreKeyBundle {
            key_id: self.key_id.clone(),
            identity_key: self.identity.encode(),
            signed_prekey: self.signed_pre_key.to_base64(),
            prekey_signature: self.signature.to_base64(),
            one_time_prekey: self.one_time_pre_key.map(|key| key.to_base64()),
        }
    }

    /// Returns the routing key identifier for this bundle.
    #[must_use]
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// Returns the owner identity.
    #[must_use]
    pub fn identity(&self) -> &PublicIdentity {
        &self.identity
    }

    /// Returns the signed prekey.
    #[must_use]
    pub fn signed_pre_key(&self) -> &PublicKey {
        &self.signed_pre_key
    }

    /// Returns the optional one-time prekey.
    #[must_use]
    pub fn one_time_pre_key(&self) -> Option<&PublicKey> {
        self.one_time_pre_key.as_ref()
    }

    /// Verifies the identity signature over the signed prekey.
    pub fn verify(&self) -> Result<(), AppError> {
        PreKeySigning::new().verify(&self.identity, &self.signed_pre_key, &self.signature)
    }
}

#[cfg(test)]
mod tests {
    use super::PublicPreKeyBundle;
    use crate::identity_key_pair::IdentityKeyPair;
    use crate::one_time_pre_key::OneTimePreKey;
    use crate::pre_key_bundle_builder::PreKeyBundleBuilder;
    use crate::signed_pre_key::SignedPreKey;

    #[test]
    fn contract_roundtrip_and_signature() {
        let identity = IdentityKeyPair::generate();
        let prekey = SignedPreKey::generate(&identity, "spk-1");
        let one_time = OneTimePreKey::generate("otpk-1");
        let bundle = PreKeyBundleBuilder::new("bundle-1")
            .identity(identity.public())
            .signed_pre_key(&prekey)
            .one_time_pre_key(&one_time)
            .build()
            .expect("bundle");
        let parsed = PublicPreKeyBundle::from_contract(&bundle).expect("parse");
        assert_eq!(parsed.to_contract().key_id, "bundle-1");
        assert!(parsed.verify().is_ok());
        assert!(parsed.one_time_pre_key().is_some());
        assert_eq!(parsed.identity(), &identity.public());
    }
}
