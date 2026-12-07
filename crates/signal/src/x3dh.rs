use contracts::PreKeyBundle;
use crypto::{KeyExchange, PublicKey, SecretKey, SharedSecret};
use errors::AppError;

use crate::identity_key_pair::IdentityKeyPair;
use crate::key_schedule::KeySchedule;
use crate::one_time_pre_key::OneTimePreKey;
use crate::public_identity::PublicIdentity;
use crate::public_pre_key_bundle::PublicPreKeyBundle;
use crate::root_key::RootKey;
use crate::signed_pre_key::SignedPreKey;

/// X3DH key agreement, deriving the shared root key both parties feed to their sessions.
///
/// DH layout (initiator `A`, responder `B`):
/// `DH1 = DH(IK_A, SPK_B)`, `DH2 = DH(EK_A, IK_B)`, `DH3 = DH(EK_A, SPK_B)`,
/// and `DH4 = DH(EK_A, OPK_B)` when the bundle carries a one-time prekey.
#[derive(Debug, Default, Clone, Copy)]
pub struct X3dh;

impl X3dh {
    /// Creates the agreement helper.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Derives the initiator root key from the responder's published bundle.
    ///
    /// Verifies the signed prekey signature before using the bundle.
    pub fn initiator_secret(
        &self,
        identity: &IdentityKeyPair,
        bundle: &PreKeyBundle,
        ephemeral: &SecretKey,
    ) -> Result<RootKey, AppError> {
        let bundle = PublicPreKeyBundle::from_contract(bundle)?;
        bundle.verify()?;
        let exchange = KeyExchange::new();
        let mut secrets = Vec::with_capacity(4);
        secrets.push(exchange.diffie_hellman(identity.dh_secret(), bundle.signed_pre_key())?);
        secrets.push(exchange.diffie_hellman(ephemeral, bundle.identity().dh())?);
        secrets.push(exchange.diffie_hellman(ephemeral, bundle.signed_pre_key())?);
        if let Some(one_time) = bundle.one_time_pre_key() {
            secrets.push(exchange.diffie_hellman(ephemeral, one_time)?);
        }
        self.root_from(&secrets)
    }

    /// Derives the responder root key from the initiator's public material.
    pub fn responder_secret(
        &self,
        identity: &IdentityKeyPair,
        signed_pre_key: &SignedPreKey,
        one_time_pre_key: Option<&OneTimePreKey>,
        initiator_identity_public: &PublicIdentity,
        ephemeral_public: &PublicKey,
    ) -> Result<RootKey, AppError> {
        signed_pre_key.verify(&identity.public())?;
        let exchange = KeyExchange::new();
        let mut secrets = Vec::with_capacity(4);
        secrets.push(
            exchange.diffie_hellman(signed_pre_key.secret(), initiator_identity_public.dh())?,
        );
        secrets.push(exchange.diffie_hellman(identity.dh_secret(), ephemeral_public)?);
        secrets.push(exchange.diffie_hellman(signed_pre_key.secret(), ephemeral_public)?);
        if let Some(one_time) = one_time_pre_key {
            secrets.push(exchange.diffie_hellman(one_time.secret(), ephemeral_public)?);
        }
        self.root_from(&secrets)
    }

    fn root_from(&self, secrets: &[SharedSecret]) -> Result<RootKey, AppError> {
        let outputs: Vec<&[u8]> = secrets
            .iter()
            .map(|secret| secret.as_bytes().as_slice())
            .collect();
        KeySchedule::new().x3dh_root(&outputs)
    }
}

#[cfg(test)]
mod tests {
    use super::X3dh;
    use crate::identity_key_pair::IdentityKeyPair;
    use crate::one_time_pre_key::OneTimePreKey;
    use crate::pre_key_bundle_builder::PreKeyBundleBuilder;
    use crate::signed_pre_key::SignedPreKey;
    use crypto::KeyExchange;

    #[test]
    fn initiator_and_responder_derive_identical_root_with_one_time_prekey() {
        let alice = IdentityKeyPair::generate();
        let bob = IdentityKeyPair::generate();
        let bob_prekey = SignedPreKey::generate(&bob, "spk-bob");
        let bob_one_time = OneTimePreKey::generate("otpk-bob");
        let bundle = PreKeyBundleBuilder::new("bob")
            .identity(bob.public())
            .signed_pre_key(&bob_prekey)
            .one_time_pre_key(&bob_one_time)
            .build()
            .expect("bundle");

        let exchange = KeyExchange::new();
        let ephemeral = exchange.generate();
        let initiator = X3dh::new()
            .initiator_secret(&alice, &bundle, &ephemeral)
            .expect("initiator");
        let responder = X3dh::new()
            .responder_secret(
                &bob,
                &bob_prekey,
                Some(&bob_one_time),
                &alice.public(),
                &exchange.public(&ephemeral),
            )
            .expect("responder");
        assert_eq!(initiator.as_bytes(), responder.as_bytes());
    }

    #[test]
    fn derives_identical_root_without_one_time_prekey() {
        let alice = IdentityKeyPair::generate();
        let bob = IdentityKeyPair::generate();
        let bob_prekey = SignedPreKey::generate(&bob, "spk-bob");
        let bundle = PreKeyBundleBuilder::new("bob")
            .identity(bob.public())
            .signed_pre_key(&bob_prekey)
            .build()
            .expect("bundle");
        let exchange = KeyExchange::new();
        let ephemeral = exchange.generate();
        let initiator = X3dh::new()
            .initiator_secret(&alice, &bundle, &ephemeral)
            .expect("initiator");
        let responder = X3dh::new()
            .responder_secret(
                &bob,
                &bob_prekey,
                None,
                &alice.public(),
                &exchange.public(&ephemeral),
            )
            .expect("responder");
        assert_eq!(initiator.to_base64(), responder.to_base64());
    }

    #[test]
    fn rejects_bundle_with_forged_signature() {
        let alice = IdentityKeyPair::generate();
        let bob = IdentityKeyPair::generate();
        let mallory = IdentityKeyPair::generate();
        let bob_prekey = SignedPreKey::generate(&bob, "spk-bob");
        let forged = SignedPreKey::generate(&mallory, "spk-mallory");
        let mut bundle = PreKeyBundleBuilder::new("bob")
            .identity(bob.public())
            .signed_pre_key(&bob_prekey)
            .build()
            .expect("bundle");
        bundle.signed_prekey = forged.public().to_base64();
        let ephemeral = KeyExchange::new().generate();
        assert!(
            X3dh::new()
                .initiator_secret(&alice, &bundle, &ephemeral)
                .is_err()
        );
    }

    #[test]
    fn responder_rejects_foreign_signed_prekey() {
        let bob = IdentityKeyPair::generate();
        let mallory = IdentityKeyPair::generate();
        let alice = IdentityKeyPair::generate();
        let foreign = SignedPreKey::generate(&mallory, "spk");
        let exchange = KeyExchange::new();
        let ephemeral = exchange.generate();
        assert!(
            X3dh::new()
                .responder_secret(
                    &bob,
                    &foreign,
                    None,
                    &alice.public(),
                    &exchange.public(&ephemeral)
                )
                .is_err()
        );
    }
}
