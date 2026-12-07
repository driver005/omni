//! Signal-style prekey handshake and Double Ratchet sessions built on `crypto`.
//!
//! # Protocol shape
//!
//! 1. A responder publishes a [`contracts::PreKeyBundle`]: its [`PublicIdentity`]
//!    (X25519 DH key plus Ed25519 signing key), a [`SignedPreKey`], and optionally a
//!    [`OneTimePreKey`]. Only public material leaves the device.
//! 2. The initiator runs [`X3dh::initiator_secret`] against that bundle and derives the same
//!    [`RootKey`] the responder derives with [`X3dh::responder_secret`].
//! 3. Both sides open a [`Session`]; the initiator bootstraps its sending chain against the
//!    responder's signed prekey, and every reply rotates the ratchet. Header ratchet keys,
//!    previous-chain lengths, and message numbers travel in plaintext; payloads are AES-256-GCM.
//! 4. The server only relays base64 [`Envelope`] strings and never holds a private key.
//!
//! Sessions are stored through [`SessionStore`]; wrap any backend in
//! [`EncryptedSessionStore`] so root keys, chain keys, and ratchet secrets never hit disk as
//! plaintext. [`MemoryPreKeyStore`] tracks published bundles and single-use one-time prekeys.
//!
//! ```ignore
//! let root = X3dh::new().initiator_secret(&alice_identity, &bundle, &ephemeral)?;
//! let mut session = Session::initiator(
//!     &root,
//!     StoredSessionBuilder::new("s1").remote_ratchet(bundle_signed_prekey)?,
//! )?;
//! let wire = session.encrypt(b"hello")?;
//! ```

mod chain_key;
mod encrypted_session_store;
mod envelope;
mod identity_key_pair;
mod key_schedule;
mod memory_pre_key_store;
mod memory_session_store;
mod message_key;
mod one_time_pre_key;
mod pre_key_bundle_builder;
mod pre_key_message;
mod pre_key_signing;
mod pre_key_store;
mod public_identity;
mod public_pre_key_bundle;
mod published_pre_key;
mod root_key;
mod session;
mod session_header;
mod session_store;
mod signed_pre_key;
mod skipped_message_key;
mod storage_key;
mod stored_session;
mod stored_session_builder;
mod x3dh;

pub use chain_key::ChainKey;
pub use encrypted_session_store::EncryptedSessionStore;
pub use envelope::Envelope;
pub use identity_key_pair::IdentityKeyPair;
pub use key_schedule::KeySchedule;
pub use memory_pre_key_store::MemoryPreKeyStore;
pub use memory_session_store::MemorySessionStore;
pub use message_key::MessageKey;
pub use one_time_pre_key::OneTimePreKey;
pub use pre_key_bundle_builder::PreKeyBundleBuilder;
pub use pre_key_message::PreKeyMessage;
pub use pre_key_signing::PreKeySigning;
pub use pre_key_store::PreKeyStore;
pub use public_identity::PublicIdentity;
pub use public_pre_key_bundle::PublicPreKeyBundle;
pub use root_key::RootKey;
pub use session::Session;
pub use session_header::SessionHeader;
pub use session_store::SessionStore;
pub use signed_pre_key::SignedPreKey;
pub use skipped_message_key::SkippedMessageKey;
pub use storage_key::StorageKey;
pub use stored_session::StoredSession;
pub use stored_session_builder::StoredSessionBuilder;
pub use x3dh::X3dh;
