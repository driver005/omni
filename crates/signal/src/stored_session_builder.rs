use crypto::{KeyExchange, PublicKey, SecretKey};
use errors::AppError;

use crate::envelope::Envelope;
use crate::key_schedule::KeySchedule;
use crate::root_key::RootKey;
use crate::signed_pre_key::SignedPreKey;
use crate::stored_session::StoredSession;

/// Builds a [`StoredSession`], bootstrapping the double ratchet from an X3DH root key.
///
/// The initiator needs the responder's bootstrap ratchet key (its signed prekey) and starts
/// with a sending chain derived by `KDF_RK(root, DH(fresh_local, remote))`. The responder
/// needs its own ratchet keypair (the signed prekey secret) and starts with no chains; the
/// first inbound message triggers the first DH ratchet step.
#[derive(Debug, Clone)]
pub struct StoredSessionBuilder {
    session_id: String,
    local_key_id: String,
    remote_key_id: String,
    version: u8,
    max_skipped_keys: usize,
    remote_ratchet: Option<PublicKey>,
    local_ratchet: Option<(SecretKey, PublicKey)>,
}

impl StoredSessionBuilder {
    /// Default cap on retained skipped message keys.
    pub const DEFAULT_MAX_SKIPPED_KEYS: usize = 100;

    /// Starts a session record for `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            local_key_id: String::new(),
            remote_key_id: String::new(),
            version: Envelope::VERSION,
            max_skipped_keys: Self::DEFAULT_MAX_SKIPPED_KEYS,
            remote_ratchet: None,
            local_ratchet: None,
        }
    }

    /// Sets the local prekey identifier.
    #[must_use]
    pub fn local_key_id(mut self, key_id: impl Into<String>) -> Self {
        self.local_key_id = key_id.into();
        self
    }

    /// Sets the remote prekey identifier.
    #[must_use]
    pub fn remote_key_id(mut self, key_id: impl Into<String>) -> Self {
        self.remote_key_id = key_id.into();
        self
    }

    /// Sets the protocol version written into envelopes.
    #[must_use]
    pub fn version(mut self, version: u8) -> Self {
        self.version = version;
        self
    }

    /// Sets how many out-of-order message keys may be retained.
    #[must_use]
    pub fn max_skipped_keys(mut self, limit: usize) -> Self {
        self.max_skipped_keys = limit;
        self
    }

    /// Sets the remote ratchet public key (initiator: the responder's signed prekey).
    #[must_use]
    pub fn remote_ratchet(mut self, key: &PublicKey) -> Self {
        self.remote_ratchet = Some(*key);
        self
    }

    /// Sets the local ratchet keypair (responder: its signed prekey pair).
    #[must_use]
    pub fn ratchet_keypair(mut self, secret: SecretKey, public: PublicKey) -> Self {
        self.local_ratchet = Some((secret, public));
        self
    }

    /// Sets the local ratchet keypair from a signed prekey.
    #[must_use]
    pub fn signed_pre_key(self, pre_key: &SignedPreKey) -> Self {
        self.ratchet_keypair(pre_key.secret().clone(), *pre_key.public())
    }

    /// Builds the initiator's view and performs the initial DH ratchet step.
    pub fn initiator(self, root: &RootKey) -> Result<StoredSession, AppError> {
        let remote = self.remote_ratchet.ok_or_else(|| {
            AppError::Crypto("initiator session requires a remote ratchet key".to_owned())
        })?;
        let exchange = KeyExchange::new();
        let (secret, public) = match self.local_ratchet {
            Some(pair) => pair,
            None => {
                let secret = exchange.generate();
                let public = exchange.public(&secret);
                (secret, public)
            }
        };
        let dh = exchange.diffie_hellman(&secret, &remote)?;
        let (root, send_chain) = KeySchedule::new().kdf_rk(root, &dh)?;
        Ok(StoredSession {
            session_id: self.session_id,
            local_key_id: self.local_key_id,
            remote_key_id: self.remote_key_id,
            version: self.version,
            root_key: root,
            local_ratchet_secret: secret,
            local_ratchet_public: public,
            remote_ratchet_public: Some(remote),
            send_chain_key: Some(send_chain),
            recv_chain_key: None,
            send_counter: 0,
            recv_counter: 0,
            previous_send_length: 0,
            skipped: std::collections::BTreeMap::new(),
            max_skipped_keys: self.max_skipped_keys,
        })
    }

    /// Builds the responder's view, which waits for the first inbound ratchet key.
    pub fn responder(self, root: &RootKey) -> Result<StoredSession, AppError> {
        let (secret, public) = self.local_ratchet.ok_or_else(|| {
            AppError::Crypto("responder session requires a local ratchet keypair".to_owned())
        })?;
        Ok(StoredSession {
            session_id: self.session_id,
            local_key_id: self.local_key_id,
            remote_key_id: self.remote_key_id,
            version: self.version,
            root_key: root.clone(),
            local_ratchet_secret: secret,
            local_ratchet_public: public,
            remote_ratchet_public: None,
            send_chain_key: None,
            recv_chain_key: None,
            send_counter: 0,
            recv_counter: 0,
            previous_send_length: 0,
            skipped: std::collections::BTreeMap::new(),
            max_skipped_keys: self.max_skipped_keys,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::StoredSessionBuilder;
    use crate::identity_key_pair::IdentityKeyPair;
    use crate::root_key::RootKey;
    use crate::signed_pre_key::SignedPreKey;

    #[test]
    fn initiator_bootstraps_sending_chain() {
        let prekey = SignedPreKey::generate(&IdentityKeyPair::generate(), "spk");
        let state = StoredSessionBuilder::new("s")
            .local_key_id("a")
            .remote_key_id("b")
            .max_skipped_keys(5)
            .remote_ratchet(prekey.public())
            .initiator(&RootKey::new([6_u8; 32]))
            .expect("initiator");
        assert_eq!(state.session_id(), "s");
        assert_eq!(state.local_key_id(), "a");
        assert_eq!(state.remote_key_id(), "b");
        assert_eq!(state.max_skipped_keys(), 5);
        assert_eq!(state.version(), 2);
        assert_eq!(state.remote_ratchet_public(), Some(prekey.public()));
        assert_eq!(state.send_counter(), 0);
        assert_eq!(state.skipped_count(), 0);
    }

    #[test]
    fn responder_waits_for_first_ratchet_key() {
        let generated = IdentityKeyPair::generate();
        let prekey = SignedPreKey::generate(&generated, "spk");
        let state = StoredSessionBuilder::new("s")
            .signed_pre_key(&prekey)
            .responder(&RootKey::new([6_u8; 32]))
            .expect("responder");
        assert_eq!(state.local_ratchet_public(), prekey.public());
        assert!(state.remote_ratchet_public().is_none());
        assert_eq!(state.send_counter(), 0);
    }

    #[test]
    fn missing_bootstrap_keys_are_rejected() {
        let root = RootKey::new([6_u8; 32]);
        assert!(StoredSessionBuilder::new("s").initiator(&root).is_err());
        assert!(StoredSessionBuilder::new("s").responder(&root).is_err());
    }
}
