use crate::core::ConnectorError;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Computes the Rapyd request signature.
///
/// The canonical string is the lowercase method, the request path, the salt, the unix
/// timestamp, the access key, the secret key, and the exact JSON body, concatenated without
/// separators. The signature is the lowercase hex HMAC-SHA256 of that string keyed by the
/// secret key.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct RapydSignature;

impl RapydSignature {
    /// Signs one request, returning lowercase hex.
    pub(crate) fn sign(
        secret_key: &str,
        method: &str,
        path: &str,
        salt: &str,
        timestamp: &str,
        access_key: &str,
        body: &str,
    ) -> Result<String, ConnectorError> {
        let mut canonical = String::with_capacity(
            method.len()
                + path.len()
                + salt.len()
                + timestamp.len()
                + access_key.len()
                + secret_key.len()
                + body.len(),
        );
        canonical.push_str(&method.to_ascii_lowercase());
        canonical.push_str(path);
        canonical.push_str(salt);
        canonical.push_str(timestamp);
        canonical.push_str(access_key);
        canonical.push_str(secret_key);
        canonical.push_str(body);
        let mut mac = Hmac::<Sha256>::new_from_slice(secret_key.as_bytes())
            .map_err(|_| ConnectorError::new("signing_error", "invalid signing key", false))?;
        mac.update(canonical.as_bytes());
        Ok(hex::encode(mac.finalize().into_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::RapydSignature;

    #[test]
    fn signs_a_known_rapyd_request() {
        let signature = RapydSignature::sign(
            "secret",
            "post",
            "/payments",
            "abcdef",
            "1700000000",
            "access",
            "{\"amount\":100}",
        )
        .expect("signature");

        assert_eq!(
            signature,
            "77d6e73f8ac51623b02d40e304a2f357673deccdda6d0785a5904a0e90e85bc7"
        );
    }

    #[test]
    fn method_is_lowercased() {
        let lower =
            RapydSignature::sign("secret", "post", "/payments", "salt", "1", "access", "{}")
                .expect("lower");
        let upper =
            RapydSignature::sign("secret", "POST", "/payments", "salt", "1", "access", "{}")
                .expect("upper");
        assert_eq!(lower, upper);
    }

    #[test]
    fn body_participates_in_the_signature() {
        let first =
            RapydSignature::sign("secret", "post", "/payments", "salt", "1", "access", "{}")
                .expect("first");
        let second =
            RapydSignature::sign("secret", "post", "/payments", "salt", "1", "access", "[]")
                .expect("second");
        assert_ne!(first, second);
    }
}
