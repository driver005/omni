use contracts::PreKeyBundle;
use crypto::PublicKey;
use errors::AppError;

use crate::one_time_pre_key::OneTimePreKey;
use crate::public_identity::PublicIdentity;
use crate::public_pre_key_bundle::PublicPreKeyBundle;
use crate::signed_pre_key::SignedPreKey;

/// Builds the server-facing [`PreKeyBundle`] from public halves only.
///
/// The builder never stores a secret key: it copies the public prekey material and the
/// identity signature, so a bundle can be published by a server that holds no private key.
#[derive(Debug, Clone, Default)]
pub struct PreKeyBundleBuilder {
    key_id: String,
    identity: Option<PublicIdentity>,
    signed_pre_key: Option<PublicKey>,
    signature: Option<crypto::Signature>,
    one_time_pre_key: Option<PublicKey>,
}

impl PreKeyBundleBuilder {
    /// Starts a bundle with the routing key identifier.
    #[must_use]
    pub fn new(key_id: impl Into<String>) -> Self {
        Self {
            key_id: key_id.into(),
            ..Self::default()
        }
    }

    /// Sets the owner identity (public halves only).
    #[must_use]
    pub fn identity(mut self, identity: PublicIdentity) -> Self {
        self.identity = Some(identity);
        self
    }

    /// Copies the public half and signature from a signed prekey.
    #[must_use]
    pub fn signed_pre_key(mut self, pre_key: &SignedPreKey) -> Self {
        self.signed_pre_key = Some(*pre_key.public());
        self.signature = Some(*pre_key.signature());
        self
    }

    /// Copies the public half of an optional one-time prekey.
    #[must_use]
    pub fn one_time_pre_key(mut self, pre_key: &OneTimePreKey) -> Self {
        self.one_time_pre_key = Some(*pre_key.public());
        self
    }

    /// Produces the contract, verifying the identity signature over the signed prekey.
    pub fn build(self) -> Result<PreKeyBundle, AppError> {
        let identity = self
            .identity
            .ok_or_else(|| AppError::Crypto("prekey bundle requires an identity key".to_owned()))?;
        let signed_pre_key = self
            .signed_pre_key
            .ok_or_else(|| AppError::Crypto("prekey bundle requires a signed prekey".to_owned()))?;
        let signature = self.signature.ok_or_else(|| {
            AppError::Crypto("prekey bundle requires a prekey signature".to_owned())
        })?;
        let bundle = PublicPreKeyBundle::from_contract(&PreKeyBundle {
            key_id: self.key_id,
            identity_key: identity.encode(),
            signed_prekey: signed_pre_key.to_base64(),
            prekey_signature: signature.to_base64(),
            one_time_prekey: self.one_time_pre_key.map(|key| key.to_base64()),
        })?;
        bundle.verify()?;
        Ok(bundle.to_contract())
    }
}

#[cfg(test)]
mod tests {
    use super::PreKeyBundleBuilder;
    use crate::identity_key_pair::IdentityKeyPair;
    use crate::one_time_pre_key::OneTimePreKey;
    use crate::signed_pre_key::SignedPreKey;
    use crypto::PublicKey;

    #[test]
    fn requires_identity_and_signed_prekey() {
        let identity = IdentityKeyPair::generate();
        let prekey = SignedPreKey::generate(&identity, "spk-1");
        assert!(PreKeyBundleBuilder::new("b").build().is_err());
        assert!(
            PreKeyBundleBuilder::new("b")
                .identity(identity.public())
                .build()
                .is_err()
        );
        assert!(
            PreKeyBundleBuilder::new("b")
                .signed_pre_key(&prekey)
                .build()
                .is_err()
        );
    }

    #[test]
    fn builds_without_one_time_prekey() {
        let identity = IdentityKeyPair::generate();
        let prekey = SignedPreKey::generate(&identity, "spk-1");
        let bundle = PreKeyBundleBuilder::new("b")
            .identity(identity.public())
            .signed_pre_key(&prekey)
            .build()
            .expect("bundle");
        assert_eq!(bundle.key_id, "b");
        assert!(bundle.one_time_prekey.is_none());
        assert_eq!(bundle.signed_prekey, prekey.public().to_base64());
        assert_eq!(bundle.identity_key, identity.public().encode());
        assert_eq!(
            PublicKey::from_base64(&bundle.signed_prekey).expect("public key"),
            *prekey.public()
        );
    }

    #[test]
    fn public_bundle_json_contains_no_secret_material() {
        let identity = IdentityKeyPair::generate();
        let prekey = SignedPreKey::generate(&identity, "spk-1");
        let one_time = OneTimePreKey::generate("otpk-1");
        let bundle = PreKeyBundleBuilder::new("bundle-1")
            .identity(identity.public())
            .signed_pre_key(&prekey)
            .one_time_pre_key(&one_time)
            .build()
            .expect("bundle");
        let json = serde_json::to_string(&bundle).expect("json");
        assert!(!json.contains("secret"));
        assert!(!json.contains(&identity.dh_secret().to_base64()));
        assert!(!json.contains(&identity.dh_secret().to_hex()));
        assert!(!json.contains(&prekey.secret().to_base64()));
        assert!(!json.contains(&one_time.secret().to_base64()));
        let signing_secret = utils::HexCodec.encode(&identity.signer().secret_bytes());
        assert!(!json.contains(&signing_secret));
        assert!(json.contains(&bundle.identity_key));
    }
}
