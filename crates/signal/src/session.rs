use crypto::{Cipher, Ciphertext, PublicKey};
use errors::AppError;
use utils::Base64Codec;

use crate::envelope::Envelope;
use crate::key_schedule::KeySchedule;
use crate::root_key::RootKey;
use crate::session_header::SessionHeader;
use crate::skipped_message_key::SkippedMessageKey;
use crate::stored_session::StoredSession;
use crate::stored_session_builder::StoredSessionBuilder;

/// A Double Ratchet session started from an X3DH root key.
///
/// State per session: local ratchet keypair, remote ratchet public key, root key, sending and
/// receiving chain keys, send/receive counters, previous sending chain length, and bounded
/// skipped message keys. Each message is an opaque base64 envelope carrying
/// `{version, header, nonce, ciphertext}` where the header names the sender's ratchet key,
/// its previous chain length, and the message number.
#[derive(Debug, Clone)]
pub struct Session {
    state: StoredSession,
}

impl Session {
    /// Builds the initiator side and performs the initial DH ratchet step.
    ///
    /// The builder must carry the responder's bootstrap ratchet key via
    /// [`StoredSessionBuilder::remote_ratchet`].
    pub fn initiator(root: &RootKey, builder: StoredSessionBuilder) -> Result<Self, AppError> {
        Ok(Self {
            state: builder.initiator(root)?,
        })
    }

    /// Builds the responder side, which ratchets on the first inbound message.
    ///
    /// The builder must carry the responder's ratchet keypair via
    /// [`StoredSessionBuilder::ratchet_keypair`] or [`StoredSessionBuilder::signed_pre_key`].
    pub fn responder(root: &RootKey, builder: StoredSessionBuilder) -> Result<Self, AppError> {
        Ok(Self {
            state: builder.responder(root)?,
        })
    }

    /// Restores a session from persisted state.
    #[must_use]
    pub fn from_stored(state: StoredSession) -> Self {
        Self { state }
    }

    /// Returns a snapshot suitable for storage.
    #[must_use]
    pub fn to_stored(&self) -> StoredSession {
        self.state.clone()
    }

    /// Returns the session identifier.
    #[must_use]
    pub fn session_id(&self) -> &str {
        self.state.session_id()
    }

    /// Returns the current local ratchet public key.
    #[must_use]
    pub fn local_ratchet_public(&self) -> &PublicKey {
        self.state.local_ratchet_public()
    }

    /// Returns the remote ratchet public key, once one has been observed.
    #[must_use]
    pub fn remote_ratchet_public(&self) -> Option<&PublicKey> {
        self.state.remote_ratchet_public()
    }

    /// Returns the length of the previous sending chain.
    #[must_use]
    pub fn previous_send_length(&self) -> u64 {
        self.state.previous_send_length()
    }

    /// Returns how many messages this side has sent on the current chain.
    #[must_use]
    pub fn send_counter(&self) -> u64 {
        self.state.send_counter()
    }

    /// Returns how many messages this side has received or skipped on the current chain.
    #[must_use]
    pub fn recv_counter(&self) -> u64 {
        self.state.recv_counter()
    }

    /// Encrypts `plaintext` into a base64 envelope, advancing the sending chain.
    ///
    /// If no sending chain exists for the current remote ratchet key, a fresh ratchet keypair
    /// is generated and `KDF_RK(root, DH(local, remote))` seeds the new chain.
    pub fn encrypt(&mut self, plaintext: &[u8]) -> Result<String, AppError> {
        let mut candidate = self.state.clone();
        let (message_key, counter, previous_length) = candidate.next_sending_key()?;
        let header = SessionHeader::new(
            candidate.session_id.clone(),
            candidate.local_ratchet_public.to_base64(),
            previous_length,
            counter,
        );
        let cipher = Cipher::new(&KeySchedule::new().message_cipher_key(&message_key)?);
        let sealed = cipher.encrypt_with_aad(plaintext, header.encode()?.as_bytes())?;
        self.state = candidate;
        Envelope::new(
            self.state.version,
            header,
            Base64Codec.encode(sealed.nonce()),
            Base64Codec.encode(sealed.data()),
        )
        .encode()
    }

    /// Decrypts a base64 envelope, performing a DH ratchet step when the header names a new
    /// remote ratchet key.
    ///
    /// Skipped keys from earlier chains stay usable up to the configured cap. State advances
    /// only after authentication succeeds, so a tampered message leaves the session usable.
    pub fn decrypt(&mut self, envelope: &str) -> Result<Vec<u8>, AppError> {
        let envelope = Envelope::decode(envelope)?;
        if !envelope.is_ratcheted() {
            return Err(AppError::Crypto(
                "legacy version 1 envelope has no ratchet header".to_owned(),
            ));
        }
        if envelope.header().session_id() != self.state.session_id {
            return Err(AppError::Crypto(
                "envelope belongs to a different session".to_owned(),
            ));
        }
        let header = envelope.header();
        let remote = header.ratchet_public()?;
        let counter = header.counter();
        let skipped_key = SkippedMessageKey::new(&remote, counter);
        let mut candidate = self.state.clone();
        let message_key = match candidate.take_skipped(&skipped_key) {
            Some(message_key) => message_key,
            None => {
                if candidate.remote_ratchet_public() != Some(&remote) {
                    candidate.skip_previous_chain(header.previous_chain_length())?;
                    candidate.dh_ratchet(&remote)?;
                }
                candidate.take_receiving_key(counter)?
            }
        };
        let cipher = Cipher::new(&KeySchedule::new().message_cipher_key(&message_key)?);
        let nonce = envelope.nonce_bytes()?;
        let data = Base64Codec
            .decode(envelope.ciphertext())
            .map_err(|error| AppError::Crypto(format!("invalid envelope ciphertext: {error}")))?;
        let sealed = Ciphertext::new(nonce, data);
        let plaintext = cipher.decrypt_with_aad(&sealed, header.encode()?.as_bytes())?;
        self.state = candidate;
        Ok(plaintext)
    }
}

#[cfg(test)]
mod tests {
    use super::Session;
    use crate::envelope::Envelope;
    use crate::identity_key_pair::IdentityKeyPair;
    use crate::pre_key_bundle_builder::PreKeyBundleBuilder;
    use crate::root_key::RootKey;
    use crate::session_header::SessionHeader;
    use crate::signed_pre_key::SignedPreKey;
    use crate::stored_session_builder::StoredSessionBuilder;
    use crate::x3dh::X3dh;
    use crypto::KeyExchange;

    macro_rules! bootstrap {
        () => {{
            let prekey = SignedPreKey::generate(&IdentityKeyPair::generate(), "spk");
            let root = RootKey::new([9_u8; 32]);
            let alice = Session::initiator(
                &root,
                StoredSessionBuilder::new("session-1").remote_ratchet(prekey.public()),
            )
            .expect("initiator");
            let bob = Session::responder(
                &root,
                StoredSessionBuilder::new("session-1").signed_pre_key(&prekey),
            )
            .expect("responder");
            (alice, bob)
        }};
    }

    #[test]
    fn encrypts_and_decrypts_both_directions() {
        let (mut alice, mut bob) = bootstrap!();
        let from_alice = alice.encrypt(b"hello bob").expect("encrypt");
        assert_eq!(bob.decrypt(&from_alice).expect("decrypt"), b"hello bob");
        let from_bob = bob.encrypt(b"hello alice").expect("encrypt");
        assert_eq!(alice.decrypt(&from_bob).expect("decrypt"), b"hello alice");
        assert_eq!(alice.recv_counter(), 1);
        assert_eq!(bob.recv_counter(), 1);
        assert_eq!(bob.send_counter(), 1);
    }

    #[test]
    fn handles_out_of_order_messages() {
        let (mut alice, mut bob) = bootstrap!();
        let first = alice.encrypt(b"one").expect("encrypt");
        let second = alice.encrypt(b"two").expect("encrypt");
        let third = alice.encrypt(b"three").expect("encrypt");
        assert_eq!(bob.decrypt(&third).expect("third"), b"three");
        assert_eq!(bob.decrypt(&first).expect("first"), b"one");
        assert_eq!(bob.decrypt(&second).expect("second"), b"two");
        assert_eq!(bob.recv_counter(), 3);
        assert_eq!(bob.to_stored().skipped_count(), 0);
        assert!(bob.decrypt(&second).is_err());
    }

    #[test]
    fn enforces_skipped_key_limit() {
        let prekey = SignedPreKey::generate(&IdentityKeyPair::generate(), "spk");
        let root = RootKey::new([4_u8; 32]);
        let mut alice = Session::initiator(
            &root,
            StoredSessionBuilder::new("s")
                .remote_ratchet(prekey.public())
                .max_skipped_keys(1),
        )
        .expect("initiator");
        let mut bob = Session::responder(
            &root,
            StoredSessionBuilder::new("s")
                .signed_pre_key(&prekey)
                .max_skipped_keys(1),
        )
        .expect("responder");
        let first = alice.encrypt(b"one").expect("encrypt");
        let second = alice.encrypt(b"two").expect("encrypt");
        let third = alice.encrypt(b"three").expect("encrypt");
        assert!(bob.decrypt(&third).is_err());
        assert_eq!(bob.recv_counter(), 0);
        assert_eq!(bob.decrypt(&first).expect("first"), b"one");
        assert_eq!(bob.decrypt(&second).expect("second"), b"two");
    }

    #[test]
    fn rejects_tampered_and_foreign_envelopes() {
        let (mut alice, mut bob) = bootstrap!();
        let envelope = alice.encrypt(b"secret").expect("encrypt");
        let mut bytes = utils::Base64Codec
            .decode(&envelope)
            .expect("base64 envelope");
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        let tampered = utils::Base64Codec.encode(&bytes);
        assert!(bob.decrypt(&tampered).is_err());
        assert_eq!(bob.decrypt(&envelope).expect("valid envelope"), b"secret");

        let (_, mut other) = bootstrap!();
        let mut foreign = Session::initiator(
            &RootKey::new([1_u8; 32]),
            StoredSessionBuilder::new("session-2").remote_ratchet(alice.local_ratchet_public()),
        )
        .expect("foreign");
        let envelope = foreign.encrypt(b"x").expect("encrypt");
        assert!(other.decrypt(&envelope).is_err());
    }

    #[test]
    fn session_started_from_x3dh_roundtrips() {
        let alice_identity = IdentityKeyPair::generate();
        let bob_identity = IdentityKeyPair::generate();
        let bob_prekey = SignedPreKey::generate(&bob_identity, "spk");
        let bundle = PreKeyBundleBuilder::new("bob")
            .identity(bob_identity.public())
            .signed_pre_key(&bob_prekey)
            .build()
            .expect("bundle");
        let exchange = KeyExchange::new();
        let ephemeral = exchange.generate();
        let root_alice = X3dh::new()
            .initiator_secret(&alice_identity, &bundle, &ephemeral)
            .expect("initiator root");
        let root_bob = X3dh::new()
            .responder_secret(
                &bob_identity,
                &bob_prekey,
                None,
                &alice_identity.public(),
                &exchange.public(&ephemeral),
            )
            .expect("responder root");
        assert_eq!(root_alice.as_bytes(), root_bob.as_bytes());

        let mut alice = Session::initiator(
            &root_alice,
            StoredSessionBuilder::new("x3dh").remote_ratchet(bob_prekey.public()),
        )
        .expect("alice");
        let mut bob = Session::responder(
            &root_bob,
            StoredSessionBuilder::new("x3dh").signed_pre_key(&bob_prekey),
        )
        .expect("bob");
        let message = alice.encrypt(b"over x3dh").expect("encrypt");
        assert_eq!(bob.decrypt(&message).expect("decrypt"), b"over x3dh");
        let reply = bob.encrypt(b"over x3dh reply").expect("encrypt");
        assert_eq!(alice.decrypt(&reply).expect("decrypt"), b"over x3dh reply");
    }

    #[test]
    fn stored_state_roundtrip_keeps_session_usable() {
        let (mut alice, bob) = bootstrap!();
        let first = alice.encrypt(b"one").expect("encrypt");
        let stored = bob.to_stored();
        let mut restored = Session::from_stored(stored);
        assert_eq!(restored.decrypt(&first).expect("decrypt"), b"one");
        assert_eq!(restored.session_id(), "session-1");
    }

    #[test]
    fn dh_ratchet_advances_on_reply() {
        let (mut alice, mut bob) = bootstrap!();
        let alice_first_ratchet = *alice.local_ratchet_public();

        let first = alice.encrypt(b"a1").expect("encrypt");
        assert_eq!(bob.decrypt(&first).expect("decrypt"), b"a1");
        assert_eq!(bob.remote_ratchet_public(), Some(&alice_first_ratchet));
        let bob_first_ratchet = *bob.local_ratchet_public();
        assert_ne!(bob_first_ratchet, alice_first_ratchet);

        let reply = bob.encrypt(b"b1").expect("encrypt");
        assert_eq!(alice.decrypt(&reply).expect("decrypt"), b"b1");
        assert_eq!(alice.remote_ratchet_public(), Some(&bob_first_ratchet));
        let alice_second_ratchet = *alice.local_ratchet_public();
        assert_ne!(alice_second_ratchet, alice_first_ratchet);

        let second = alice.encrypt(b"a2").expect("encrypt");
        assert_eq!(bob.decrypt(&second).expect("decrypt"), b"a2");
        assert_eq!(bob.remote_ratchet_public(), Some(&alice_second_ratchet));
        let bob_second_ratchet = *bob.local_ratchet_public();
        assert_ne!(bob_second_ratchet, bob_first_ratchet);
        assert_eq!(bob.previous_send_length(), 1);

        let reply = bob.encrypt(b"b2").expect("encrypt");
        assert_eq!(alice.decrypt(&reply).expect("decrypt"), b"b2");
        assert_eq!(alice.remote_ratchet_public(), Some(&bob_second_ratchet));

        let third = alice.encrypt(b"a3").expect("encrypt");
        assert_eq!(bob.decrypt(&third).expect("decrypt"), b"a3");
    }

    #[test]
    fn old_ratchet_key_cannot_decrypt_new_chain() {
        let (mut alice, mut bob) = bootstrap!();
        let old_ratchet = *alice.local_ratchet_public();
        let first = alice.encrypt(b"first").expect("encrypt");
        assert_eq!(bob.decrypt(&first).expect("decrypt"), b"first");
        let reply = bob.encrypt(b"reply").expect("encrypt");
        assert_eq!(alice.decrypt(&reply).expect("decrypt"), b"reply");

        let new_chain = alice.encrypt(b"new chain").expect("encrypt");
        let envelope = Envelope::decode(&new_chain).expect("decode");
        let forged_header = SessionHeader::new(
            "session-1",
            old_ratchet.to_base64(),
            envelope.header().previous_chain_length(),
            envelope.header().counter(),
        );
        let forged = Envelope::new(
            envelope.version(),
            forged_header,
            envelope.nonce(),
            envelope.ciphertext(),
        )
        .encode()
        .expect("encode");
        assert!(bob.decrypt(&forged).is_err());
        assert_eq!(bob.decrypt(&new_chain).expect("valid"), b"new chain");
    }

    #[test]
    fn out_of_order_across_ratchet_boundary() {
        let (mut alice, mut bob) = bootstrap!();
        let first = alice.encrypt(b"m1").expect("encrypt");
        let second = alice.encrypt(b"m2").expect("encrypt");
        assert_eq!(bob.decrypt(&second).expect("m2 first"), b"m2");
        assert_eq!(bob.to_stored().skipped_count(), 1);

        let reply = bob.encrypt(b"reply").expect("encrypt");
        assert_eq!(alice.decrypt(&reply).expect("reply"), b"reply");

        let third = alice.encrypt(b"m3").expect("encrypt");
        assert_eq!(bob.decrypt(&third).expect("m3"), b"m3");
        assert_eq!(bob.decrypt(&first).expect("m1 from old chain"), b"m1");
        assert_eq!(bob.to_stored().skipped_count(), 0);
    }
}
