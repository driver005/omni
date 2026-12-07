use crypto::{Mac, SecretKey, SharedSecret};
use errors::AppError;
use hkdf::Hkdf;
use sha2::Sha256;

use crate::chain_key::ChainKey;
use crate::message_key::MessageKey;
use crate::root_key::RootKey;

/// Key derivations for X3DH and the double ratchet.
///
/// X3DH root derivation uses HKDF-SHA256 over the concatenated DH outputs. The ratchet uses
/// HKDF-SHA256 for root/chain transitions (`kdf_rk`) and HMAC-SHA256 for chain steps (`kdf_ck`).
#[derive(Debug, Default, Clone, Copy)]
pub struct KeySchedule;

impl KeySchedule {
    /// Domain separation prefix required by X3DH: 32 bytes of `0xFF`.
    pub const X3DH_PREFIX: [u8; 32] = [0xFF_u8; 32];

    /// Info string binding the X3DH root derivation to this protocol version.
    pub const X3DH_INFO: &'static [u8] = b"omni-x3dh-v1";

    /// Info string binding the DH ratchet derivation to this protocol version.
    pub const RATCHET_INFO: &'static [u8] = b"omni-ratchet-v1";

    /// Info string binding per-message AEAD keys to this protocol version.
    pub const MESSAGE_INFO: &'static [u8] = b"omni-message-v1";

    /// HMAC label that advances a chain key.
    pub const CHAIN_LABEL: u8 = 0x01;

    /// HMAC label that derives a message key from a chain key.
    pub const MESSAGE_LABEL: u8 = 0x02;

    /// Creates the schedule.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Derives the X3DH root key from the concatenated DH outputs.
    ///
    /// The input key material is `0xFF * 32 || DH1 || DH2 || DH3 [|| DH4]`, hashed with
    /// HKDF-SHA256 under a zero salt.
    pub fn x3dh_root(&self, dh_outputs: &[&[u8]]) -> Result<RootKey, AppError> {
        let mut material = Vec::with_capacity(
            Self::X3DH_PREFIX.len() + dh_outputs.iter().map(|output| output.len()).sum::<usize>(),
        );
        material.extend_from_slice(&Self::X3DH_PREFIX);
        for output in dh_outputs {
            material.extend_from_slice(output);
        }
        let salt = [0_u8; 32];
        let hkdf = Hkdf::<Sha256>::new(Some(&salt), &material);
        let mut bytes = [0_u8; RootKey::LENGTH];
        hkdf.expand(Self::X3DH_INFO, &mut bytes)
            .map_err(|_| AppError::Crypto("HKDF root key derivation failed".to_owned()))?;
        Ok(RootKey::new(bytes))
    }

    /// Double-ratchet root/chain step: `(new_root, chain) = KDF_RK(root, dh)`.
    ///
    /// HKDF-SHA256 uses the current root key as salt and the DH output as input key material,
    /// expanding 64 bytes into a fresh root key and a fresh chain key.
    pub fn kdf_rk(
        &self,
        root: &RootKey,
        dh: &SharedSecret,
    ) -> Result<(RootKey, ChainKey), AppError> {
        let hkdf = Hkdf::<Sha256>::new(Some(root.as_bytes()), dh.as_bytes());
        let mut material = [0_u8; 64];
        hkdf.expand(Self::RATCHET_INFO, &mut material)
            .map_err(|_| AppError::Crypto("HKDF ratchet derivation failed".to_owned()))?;
        let mut root_bytes = [0_u8; 32];
        let mut chain_bytes = [0_u8; 32];
        root_bytes.copy_from_slice(&material[..32]);
        chain_bytes.copy_from_slice(&material[32..]);
        Ok((RootKey::new(root_bytes), ChainKey::new(chain_bytes)))
    }

    /// Chain step: `(next_chain, message_key) = KDF_CK(chain)`, HMAC-SHA256 based.
    ///
    /// Distinct domain labels keep the message key independent of the next chain key.
    pub fn kdf_ck(&self, chain: &ChainKey) -> Result<(ChainKey, MessageKey), AppError> {
        let key = SecretKey::new(*chain.as_bytes());
        let mac = Mac::new(&key)?;
        let next = mac.sign_raw(&[Self::CHAIN_LABEL])?;
        let message = mac.sign_raw(&[Self::MESSAGE_LABEL])?;
        Ok((ChainKey::new(next), MessageKey::new(message)))
    }

    /// Derives the AES-256 key used to protect one message.
    pub fn message_cipher_key(&self, message: &MessageKey) -> Result<SecretKey, AppError> {
        let salt = [0_u8; 32];
        let hkdf = Hkdf::<Sha256>::new(Some(&salt), message.as_bytes());
        let mut bytes = [0_u8; SecretKey::LENGTH];
        hkdf.expand(Self::MESSAGE_INFO, &mut bytes)
            .map_err(|_| AppError::Crypto("HKDF message key derivation failed".to_owned()))?;
        Ok(SecretKey::new(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::KeySchedule;
    use crate::root_key::RootKey;
    use crypto::{KeyExchange, SharedSecret};

    #[test]
    fn root_depends_on_every_dh_output() {
        let schedule = KeySchedule::new();
        let dh1 = [1_u8; 32];
        let dh2 = [2_u8; 32];
        let first = schedule.x3dh_root(&[&dh1, &dh2]).expect("root");
        let second = schedule.x3dh_root(&[&dh1, &[3_u8; 32]]).expect("root");
        assert_ne!(first.as_bytes(), second.as_bytes());
        assert_eq!(
            schedule.x3dh_root(&[&dh1, &dh2]).expect("root").as_bytes(),
            first.as_bytes()
        );
    }

    #[test]
    fn ratchet_step_is_deterministic_and_directional() {
        let schedule = KeySchedule::new();
        let root = RootKey::new([7_u8; 32]);
        let exchange = KeyExchange::new();
        let alice = exchange.generate();
        let bob = exchange.generate();
        let dh = exchange
            .diffie_hellman(&alice, &exchange.public(&bob))
            .expect("dh");
        let (root_a, chain_a) = schedule.kdf_rk(&root, &dh).expect("first");
        let (root_b, chain_b) = schedule.kdf_rk(&root, &dh).expect("second");
        assert_eq!(root_a.as_bytes(), root_b.as_bytes());
        assert_eq!(chain_a.as_bytes(), chain_b.as_bytes());
        assert_ne!(root_a.as_bytes(), root.as_bytes());
        let (next_root, _) = schedule
            .kdf_rk(&root_a, &SharedSecret::new([9_u8; 32]))
            .expect("next");
        assert_ne!(next_root.as_bytes(), root_a.as_bytes());
    }

    #[test]
    fn chain_step_matches_chain_key_advance() {
        let schedule = KeySchedule::new();
        let chain = crate::chain_key::ChainKey::new([4_u8; 32]);
        let (next, message) = schedule.kdf_ck(&chain).expect("kdf_ck");
        let (advanced_message, advanced_next) = chain.advance().expect("advance");
        assert_eq!(next.as_bytes(), advanced_next.as_bytes());
        assert_eq!(message.as_bytes(), advanced_message.as_bytes());
        assert_ne!(next.as_bytes(), chain.as_bytes());
    }
}
