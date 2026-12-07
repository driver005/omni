use chrono::Utc;
use errors::AppError;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Default window, in seconds, in which a merchant webhook timestamp is accepted.
pub const DEFAULT_TOLERANCE_SECS: i64 = 300;

/// Signs and verifies merchant-facing webhook bodies.
///
/// The signed string is `"{timestamp}.{body}"` and the signature is lowercase hex
/// HMAC-SHA256 over it. Binding the timestamp into the MAC lets a receiver reject replays
/// by checking the timestamp window; [`MerchantWebhookSigner::verify`] does that check before
/// comparing the MAC in constant time.
#[derive(Clone)]
pub struct MerchantWebhookSigner {
    secret: Vec<u8>,
    tolerance_secs: i64,
}

impl MerchantWebhookSigner {
    /// Creates a signer with the default 300 second tolerance. The secret must be at least
    /// 16 bytes.
    pub fn new(secret: impl AsRef<[u8]>) -> Result<Self, AppError> {
        Self::with_tolerance(secret, DEFAULT_TOLERANCE_SECS)
    }

    /// Creates a signer with an explicit tolerance window.
    pub fn with_tolerance(secret: impl AsRef<[u8]>, tolerance_secs: i64) -> Result<Self, AppError> {
        let secret = secret.as_ref().to_vec();
        if secret.len() < 16 {
            return Err(AppError::Configuration(
                "merchant webhook secret must be at least 16 bytes".to_owned(),
            ));
        }
        if tolerance_secs <= 0 {
            return Err(AppError::Configuration(
                "merchant webhook tolerance must be positive".to_owned(),
            ));
        }
        Ok(Self {
            secret,
            tolerance_secs,
        })
    }

    /// Signs `body` for `timestamp_unix`, returning lowercase hex.
    ///
    /// HMAC accepts keys of any length, so the construction cannot fail in practice. The
    /// empty string fallback keeps the infallible signature promised to callers.
    #[must_use]
    pub fn sign(&self, timestamp_unix: i64, body: &[u8]) -> String {
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(&self.secret) else {
            return String::new();
        };
        mac.update(format!("{timestamp_unix}.").as_bytes());
        mac.update(body);
        hex::encode(mac.finalize().into_bytes())
    }

    /// Verifies a signature against the timestamp window.
    ///
    /// Returns `false` when the timestamp is older than the tolerance, when the signature is
    /// not valid hex, or when the MAC does not match. The MAC comparison is constant time.
    #[must_use]
    pub fn verify(&self, timestamp_unix: i64, body: &[u8], signature: &str) -> bool {
        let now = Utc::now().timestamp();
        if now.saturating_sub(timestamp_unix) > self.tolerance_secs {
            return false;
        }
        let Ok(supplied) = hex::decode(signature) else {
            return false;
        };
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(&self.secret) else {
            return false;
        };
        mac.update(format!("{timestamp_unix}.").as_bytes());
        mac.update(body);
        mac.verify_slice(&supplied).is_ok()
    }

    /// Configured tolerance window in seconds.
    #[must_use]
    pub fn tolerance_secs(&self) -> i64 {
        self.tolerance_secs
    }
}

#[cfg(test)]
mod tests {
    use super::MerchantWebhookSigner;

    const SECRET: &str = "merchant-secret-0123456789";

    #[test]
    fn sign_then_verify_round_trips() {
        let signer = MerchantWebhookSigner::new(SECRET).expect("signer");
        let timestamp = chrono::Utc::now().timestamp();
        let signature = signer.sign(timestamp, b"{\"event\":1}");

        assert!(signer.verify(timestamp, b"{\"event\":1}", &signature));
        assert_eq!(signer.tolerance_secs(), 300);
    }

    #[test]
    fn signature_is_lowercase_hex_of_expected_length() {
        let signer = MerchantWebhookSigner::new(SECRET).expect("signer");
        let signature = signer.sign(1_700_000_000, b"body");

        assert_eq!(signature.len(), 64);
        assert!(
            signature
                .chars()
                .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_uppercase())
        );
    }

    #[test]
    fn tampered_body_is_rejected() {
        let signer = MerchantWebhookSigner::new(SECRET).expect("signer");
        let timestamp = chrono::Utc::now().timestamp();
        let signature = signer.sign(timestamp, b"original");

        assert!(!signer.verify(timestamp, b"tampered", &signature));
    }

    #[test]
    fn tampered_timestamp_is_rejected() {
        let signer = MerchantWebhookSigner::new(SECRET).expect("signer");
        let timestamp = chrono::Utc::now().timestamp();
        let signature = signer.sign(timestamp, b"body");

        assert!(!signer.verify(timestamp - 1, b"body", &signature));
    }

    #[test]
    fn stale_timestamp_is_rejected_even_with_a_valid_mac() {
        let signer = MerchantWebhookSigner::with_tolerance(SECRET, 5).expect("signer");
        let stale = chrono::Utc::now().timestamp() - 60;
        let signature = signer.sign(stale, b"body");

        assert!(!signer.verify(stale, b"body", &signature));
    }

    #[test]
    fn wrong_secret_is_rejected() {
        let signer = MerchantWebhookSigner::new(SECRET).expect("signer");
        let other = MerchantWebhookSigner::new("another-secret-9876543210").expect("signer");
        let timestamp = chrono::Utc::now().timestamp();
        let signature = signer.sign(timestamp, b"body");

        assert!(!other.verify(timestamp, b"body", &signature));
    }

    #[test]
    fn malformed_signature_is_rejected() {
        let signer = MerchantWebhookSigner::new(SECRET).expect("signer");
        let timestamp = chrono::Utc::now().timestamp();

        assert!(!signer.verify(timestamp, b"body", "not hex"));
    }

    #[test]
    fn short_secret_and_zero_tolerance_are_rejected() {
        assert!(MerchantWebhookSigner::new("short").is_err());
        assert!(MerchantWebhookSigner::with_tolerance(SECRET, 0).is_err());
    }
}
