use errors::AppError;
use subtle::ConstantTimeEq;

use crate::public_key::PublicKey;
use crate::secret_key::SecretKey;
use crate::shared_secret::SharedSecret;

/// X25519 Diffie-Hellman over static secrets.
#[derive(Debug, Default, Clone, Copy)]
pub struct KeyExchange;

impl KeyExchange {
    /// Creates the exchange.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Generates a fresh X25519 secret.
    #[must_use]
    pub fn generate(&self) -> SecretKey {
        SecretKey::generate()
    }

    /// Derives the public key for `secret`.
    #[must_use]
    pub fn public(&self, secret: &SecretKey) -> PublicKey {
        let static_secret = x25519_dalek::StaticSecret::from(*secret.as_bytes());
        PublicKey::new(x25519_dalek::PublicKey::from(&static_secret).to_bytes())
    }

    /// Computes the shared secret between `secret` and `public`.
    ///
    /// Rejects the all-zero output produced by low-order public keys.
    pub fn diffie_hellman(
        &self,
        secret: &SecretKey,
        public: &PublicKey,
    ) -> Result<SharedSecret, AppError> {
        let static_secret = x25519_dalek::StaticSecret::from(*secret.as_bytes());
        let bytes = static_secret.diffie_hellman(public.inner()).to_bytes();
        let zero = [0_u8; SharedSecret::LENGTH];
        if bool::from(bytes.ct_eq(&zero)) {
            return Err(AppError::Crypto(
                "X25519 produced a degenerate shared secret".to_owned(),
            ));
        }
        Ok(SharedSecret::new(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::KeyExchange;

    #[test]
    fn both_sides_agree() {
        let exchange = KeyExchange::new();
        let alice = exchange.generate();
        let bob = exchange.generate();
        let alice_public = exchange.public(&alice);
        let bob_public = exchange.public(&bob);
        let left = exchange
            .diffie_hellman(&alice, &bob_public)
            .expect("alice side");
        let right = exchange
            .diffie_hellman(&bob, &alice_public)
            .expect("bob side");
        assert_eq!(left.as_bytes(), right.as_bytes());
        assert_ne!(alice_public, bob_public);
    }

    #[test]
    fn rejects_low_order_public_key() {
        let exchange = KeyExchange::new();
        let secret = exchange.generate();
        let zero_public = super::PublicKey::new([0_u8; 32]);
        assert!(exchange.diffie_hellman(&secret, &zero_public).is_err());
    }
}
