//! Symmetric and asymmetric primitives shared across the workspace.
//!
//! Keys are wrapped in dedicated types so key material never leaks through `Debug`:
//! [`SecretKey`] and [`Signer`] redact their contents, while [`PublicKey`],
//! [`VerifyingKey`], [`Signature`] and [`Ciphertext`] carry only public material.
//!
//! ```ignore
//! let key = SecretKey::generate();
//! let cipher = Cipher::new(&key);
//! let sealed = cipher.encrypt(b"payload")?;
//! assert_eq!(cipher.decrypt(&sealed)?, b"payload");
//! ```

mod cipher;
mod ciphertext;
mod digest;
mod key_exchange;
mod mac;
mod public_key;
mod random_bytes;
mod secret_key;
mod shared_secret;
mod signature;
mod signer;
mod verifier;
mod verifying_key;

pub use cipher::Cipher;
pub use ciphertext::Ciphertext;
pub use digest::Digest;
pub use key_exchange::KeyExchange;
pub use mac::Mac;
pub use public_key::PublicKey;
pub use random_bytes::RandomBytes;
pub use secret_key::SecretKey;
pub use shared_secret::SharedSecret;
pub use signature::Signature;
pub use signer::Signer;
pub use verifier::Verifier;
pub use verifying_key::VerifyingKey;
