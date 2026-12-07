use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, Key, KeyInit, Nonce};
use errors::AppError;
use rand::RngCore;
use rand::rngs::OsRng;

use crate::ciphertext::Ciphertext;
use crate::secret_key::SecretKey;

/// AES-256-GCM authenticated encryption with a fresh random nonce per message.
pub struct Cipher {
    engine: Aes256Gcm,
}

impl Cipher {
    /// Creates a cipher for `key`.
    #[must_use]
    pub fn new(key: &SecretKey) -> Self {
        let key = Key::<Aes256Gcm>::from(*key.as_bytes());
        Self {
            engine: Aes256Gcm::new(&key),
        }
    }

    /// Encrypts `plaintext` with a random nonce and no associated data.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Ciphertext, AppError> {
        self.encrypt_with_aad(plaintext, &[])
    }

    /// Encrypts `plaintext` with a random nonce, authenticating `aad`.
    pub fn encrypt_with_aad(&self, plaintext: &[u8], aad: &[u8]) -> Result<Ciphertext, AppError> {
        let mut nonce = [0_u8; Ciphertext::NONCE_LENGTH];
        OsRng.fill_bytes(&mut nonce);
        let payload = Payload {
            msg: plaintext,
            aad,
        };
        let data = self
            .engine
            .encrypt(Nonce::from_slice(&nonce), payload)
            .map_err(|_| AppError::Crypto("AES-256-GCM encryption failed".to_owned()))?;
        Ok(Ciphertext::new(nonce, data))
    }

    /// Decrypts a sealed value that carries no associated data.
    pub fn decrypt(&self, sealed: &Ciphertext) -> Result<Vec<u8>, AppError> {
        self.decrypt_with_aad(sealed, &[])
    }

    /// Decrypts a sealed value, requiring `aad` to match the encryption input.
    pub fn decrypt_with_aad(&self, sealed: &Ciphertext, aad: &[u8]) -> Result<Vec<u8>, AppError> {
        let payload = Payload {
            msg: sealed.data(),
            aad,
        };
        self.engine
            .decrypt(Nonce::from_slice(sealed.nonce()), payload)
            .map_err(|_| AppError::Crypto("AES-256-GCM authentication failed".to_owned()))
    }
}

impl std::fmt::Debug for Cipher {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Cipher(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::Cipher;
    use crate::ciphertext::Ciphertext;
    use crate::secret_key::SecretKey;

    #[test]
    fn roundtrip_with_random_nonces() {
        let key = SecretKey::generate();
        let cipher = Cipher::new(&key);
        let first = cipher.encrypt(b"hello world").expect("encrypt");
        let second = cipher.encrypt(b"hello world").expect("encrypt");
        assert_ne!(first.nonce(), second.nonce());
        assert_eq!(cipher.decrypt(&first).expect("decrypt"), b"hello world");
        assert_eq!(cipher.decrypt(&second).expect("decrypt"), b"hello world");
    }

    #[test]
    fn rejects_tampered_ciphertext() {
        let key = SecretKey::generate();
        let cipher = Cipher::new(&key);
        let sealed = cipher.encrypt(b"payload").expect("encrypt");
        let mut data = sealed.data().to_vec();
        data[0] ^= 0x01;
        let tampered = Ciphertext::new(*sealed.nonce(), data);
        assert!(cipher.decrypt(&tampered).is_err());
    }

    #[test]
    fn rejects_wrong_key_and_wrong_aad() {
        let cipher = Cipher::new(&SecretKey::generate());
        let sealed = cipher
            .encrypt_with_aad(b"payload", b"header")
            .expect("encrypt");
        assert!(
            cipher
                .decrypt_with_aad(&sealed, b"header")
                .expect("matching aad")
                == b"payload"
        );
        assert!(cipher.decrypt_with_aad(&sealed, b"other").is_err());
        let other = Cipher::new(&SecretKey::generate());
        assert!(other.decrypt_with_aad(&sealed, b"header").is_err());
    }
}
