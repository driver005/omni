use std::collections::BTreeMap;

use crypto::{KeyExchange, PublicKey, SecretKey};
use errors::AppError;

use crate::chain_key::ChainKey;
use crate::key_schedule::KeySchedule;
use crate::message_key::MessageKey;
use crate::root_key::RootKey;
use crate::skipped_message_key::SkippedMessageKey;

/// Persisted double-ratchet state for one session.
///
/// Holds both ratchet keypairs, both chain keys, counters, and retained skipped message keys.
/// This is plaintext secret state: `serde` output includes secrets, so it must be wrapped by
/// [`EncryptedSessionStore`](crate::EncryptedSessionStore) before leaving the process.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StoredSession {
    pub(crate) session_id: String,
    pub(crate) local_key_id: String,
    pub(crate) remote_key_id: String,
    pub(crate) version: u8,
    pub(crate) root_key: RootKey,
    pub(crate) local_ratchet_secret: SecretKey,
    pub(crate) local_ratchet_public: PublicKey,
    pub(crate) remote_ratchet_public: Option<PublicKey>,
    pub(crate) send_chain_key: Option<ChainKey>,
    pub(crate) recv_chain_key: Option<ChainKey>,
    pub(crate) send_counter: u64,
    pub(crate) recv_counter: u64,
    pub(crate) previous_send_length: u64,
    pub(crate) skipped: BTreeMap<SkippedMessageKey, MessageKey>,
    pub(crate) max_skipped_keys: usize,
}

impl StoredSession {
    /// Returns the session identifier.
    #[must_use]
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Returns the local key identifier.
    #[must_use]
    pub fn local_key_id(&self) -> &str {
        &self.local_key_id
    }

    /// Returns the remote key identifier.
    #[must_use]
    pub fn remote_key_id(&self) -> &str {
        &self.remote_key_id
    }

    /// Returns the protocol version written into envelopes.
    #[must_use]
    pub fn version(&self) -> u8 {
        self.version
    }

    /// Returns the local ratchet public key.
    #[must_use]
    pub fn local_ratchet_public(&self) -> &PublicKey {
        &self.local_ratchet_public
    }

    /// Returns the remote ratchet public key, once one has been observed.
    #[must_use]
    pub fn remote_ratchet_public(&self) -> Option<&PublicKey> {
        self.remote_ratchet_public.as_ref()
    }

    /// Returns the length of the previous sending chain.
    #[must_use]
    pub fn previous_send_length(&self) -> u64 {
        self.previous_send_length
    }

    /// Returns how many messages have been sent on the current chain.
    #[must_use]
    pub fn send_counter(&self) -> u64 {
        self.send_counter
    }

    /// Returns how many messages have been received or skipped on the current chain.
    #[must_use]
    pub fn recv_counter(&self) -> u64 {
        self.recv_counter
    }

    /// Returns the configured maximum number of retained skipped keys.
    #[must_use]
    pub fn max_skipped_keys(&self) -> usize {
        self.max_skipped_keys
    }

    /// Returns the number of retained skipped message keys.
    #[must_use]
    pub fn skipped_count(&self) -> usize {
        self.skipped.len()
    }

    /// Returns the root key, for diagnostics only.
    #[must_use]
    pub fn root_key(&self) -> &RootKey {
        &self.root_key
    }

    /// Ensures a sending chain exists, performing a DH ratchet step if it does not.
    ///
    /// Generates a fresh local ratchet keypair and derives `KDF_RK(root, DH(local, remote))`.
    pub(crate) fn ensure_sending_chain(&mut self) -> Result<(), AppError> {
        if self.send_chain_key.is_some() {
            return Ok(());
        }
        let remote = self.remote_ratchet_public.ok_or_else(|| {
            AppError::Crypto("cannot send before a remote ratchet key is known".to_owned())
        })?;
        let exchange = KeyExchange::new();
        let secret = exchange.generate();
        let public = exchange.public(&secret);
        let dh = exchange.diffie_hellman(&secret, &remote)?;
        let (root, chain) = KeySchedule::new().kdf_rk(&self.root_key, &dh)?;
        self.previous_send_length = self.send_counter;
        self.send_counter = 0;
        self.local_ratchet_secret = secret;
        self.local_ratchet_public = public;
        self.root_key = root;
        self.send_chain_key = Some(chain);
        Ok(())
    }

    /// Advances the sending chain and returns `(message_key, header_counter)`.
    pub(crate) fn next_sending_key(&mut self) -> Result<(MessageKey, u64, u64), AppError> {
        self.ensure_sending_chain()?;
        let chain = self
            .send_chain_key
            .as_ref()
            .ok_or_else(|| AppError::Crypto("sending chain missing".to_owned()))?;
        let (message_key, next) = chain.advance()?;
        let counter = self.send_counter;
        self.send_chain_key = Some(next);
        self.send_counter = counter + 1;
        Ok((message_key, counter, self.previous_send_length))
    }

    /// Performs a full DH ratchet step on receiving `remote`.
    ///
    /// Derives the receiving chain from the current local keypair, then generates a fresh
    /// local ratchet keypair and derives a sending chain for replies.
    pub(crate) fn dh_ratchet(&mut self, remote: &PublicKey) -> Result<(), AppError> {
        let exchange = KeyExchange::new();
        let dh = exchange.diffie_hellman(&self.local_ratchet_secret, remote)?;
        let (root, recv_chain) = KeySchedule::new().kdf_rk(&self.root_key, &dh)?;
        self.previous_send_length = self.send_counter;
        self.send_counter = 0;
        self.recv_counter = 0;
        self.remote_ratchet_public = Some(*remote);
        self.root_key = root;
        self.recv_chain_key = Some(recv_chain);

        let secret = exchange.generate();
        let public = exchange.public(&secret);
        let dh_reply = exchange.diffie_hellman(&secret, remote)?;
        let (root, send_chain) = KeySchedule::new().kdf_rk(&self.root_key, &dh_reply)?;
        self.root_key = root;
        self.send_chain_key = Some(send_chain);
        self.local_ratchet_secret = secret;
        self.local_ratchet_public = public;
        Ok(())
    }

    /// Retains message keys from the previous receiving chain up to `until`.
    ///
    /// Called when a new remote ratchet key arrives: the header's previous-chain length says
    /// how many messages the sender produced on the chain the receiver is leaving.
    pub(crate) fn skip_previous_chain(&mut self, until: u64) -> Result<(), AppError> {
        if self.recv_chain_key.is_none() || until <= self.recv_counter {
            return Ok(());
        }
        let remote = self.remote_ratchet_public.ok_or_else(|| {
            AppError::Crypto("previous chain has no remote ratchet key".to_owned())
        })?;
        let gap = until - self.recv_counter;
        if gap as usize > self.max_skipped_keys {
            return Err(AppError::Crypto(format!(
                "previous chain gap of {gap} exceeds skipped message key limit of {}",
                self.max_skipped_keys
            )));
        }
        while self.recv_counter < until {
            let chain = self
                .recv_chain_key
                .as_ref()
                .ok_or_else(|| AppError::Crypto("previous receiving chain missing".to_owned()))?;
            let (message_key, next) = chain.advance()?;
            self.recv_chain_key = Some(next);
            self.insert_skipped(
                SkippedMessageKey::new(&remote, self.recv_counter),
                message_key,
            );
            self.recv_counter += 1;
        }
        Ok(())
    }

    /// Derives the receiving key for `counter`, retaining keys for any gaps.
    pub(crate) fn take_receiving_key(&mut self, counter: u64) -> Result<MessageKey, AppError> {
        if counter < self.recv_counter {
            return Err(AppError::Crypto(format!(
                "no retained message key for counter {counter}"
            )));
        }
        let remote = self
            .remote_ratchet_public
            .ok_or_else(|| AppError::Crypto("receiving chain has no remote key".to_owned()))?;
        let gap = counter - self.recv_counter;
        if gap as usize > self.max_skipped_keys.saturating_sub(self.skipped.len()) {
            return Err(AppError::Crypto(format!(
                "skipped message key limit of {} exceeded",
                self.max_skipped_keys
            )));
        }
        while self.recv_counter < counter {
            let chain = self
                .recv_chain_key
                .as_ref()
                .ok_or_else(|| AppError::Crypto("receiving chain missing".to_owned()))?;
            let (message_key, next) = chain.advance()?;
            self.recv_chain_key = Some(next);
            self.insert_skipped(
                SkippedMessageKey::new(&remote, self.recv_counter),
                message_key,
            );
            self.recv_counter += 1;
        }
        let chain = self
            .recv_chain_key
            .as_ref()
            .ok_or_else(|| AppError::Crypto("receiving chain missing".to_owned()))?;
        let (message_key, next) = chain.advance()?;
        self.recv_chain_key = Some(next);
        self.recv_counter = counter + 1;
        Ok(message_key)
    }

    /// Removes and returns a retained key for an out-of-order message, if present.
    pub(crate) fn take_skipped(&mut self, key: &SkippedMessageKey) -> Option<MessageKey> {
        self.skipped.remove(key)
    }

    /// Retains `message_key`, evicting the oldest entry once the cap is exceeded.
    pub(crate) fn insert_skipped(&mut self, key: SkippedMessageKey, message_key: MessageKey) {
        self.skipped.insert(key, message_key);
        while self.skipped.len() > self.max_skipped_keys {
            let oldest = self.skipped.keys().next().copied();
            match oldest {
                Some(key) => {
                    self.skipped.remove(&key);
                }
                None => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::root_key::RootKey;
    use crate::skipped_message_key::SkippedMessageKey;
    use crate::stored_session_builder::StoredSessionBuilder;
    use crypto::{KeyExchange, PublicKey};

    #[test]
    fn evicts_oldest_skipped_key_over_cap() {
        let remote = PublicKey::new([3_u8; 32]);
        let mut state = StoredSessionBuilder::new("s")
            .remote_ratchet(&remote)
            .max_skipped_keys(2)
            .initiator(&RootKey::new([1_u8; 32]))
            .expect("state");
        state.insert_skipped(
            SkippedMessageKey::new(&remote, 0),
            crate::message_key::MessageKey::new([1_u8; 32]),
        );
        state.insert_skipped(
            SkippedMessageKey::new(&remote, 1),
            crate::message_key::MessageKey::new([2_u8; 32]),
        );
        state.insert_skipped(
            SkippedMessageKey::new(&remote, 2),
            crate::message_key::MessageKey::new([3_u8; 32]),
        );
        assert_eq!(state.skipped_count(), 2);
        assert!(
            state
                .take_skipped(&SkippedMessageKey::new(&remote, 0))
                .is_none()
        );
        assert!(
            state
                .take_skipped(&SkippedMessageKey::new(&remote, 2))
                .is_some()
        );
    }

    #[test]
    fn sending_chain_bootstrap_uses_dh_ratchet() {
        let exchange = KeyExchange::new();
        let responder = exchange.generate();
        let responder_public = exchange.public(&responder);
        let state = StoredSessionBuilder::new("s")
            .remote_ratchet(&responder_public)
            .initiator(&RootKey::new([5_u8; 32]))
            .expect("state");
        assert_eq!(state.remote_ratchet_public(), Some(&responder_public));
        assert_eq!(state.send_counter(), 0);
        assert_eq!(state.previous_send_length(), 0);
    }
}
