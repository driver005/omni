use contracts::{ControlToken, ResultRequest};
use errors::AppError;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Signs and verifies worker result webhooks.
///
/// The canonical form is length-prefixed so field boundaries cannot be shifted:
/// `task_id`, `success`, `output_ciphertext`, `output_key_id`, then every control token field
/// including its `mac`. The payload is never parsed or logged.
#[derive(Clone)]
pub struct WebhookSigner {
    key: Vec<u8>,
}

impl WebhookSigner {
    /// Creates a signer. The secret must be at least 16 bytes.
    pub fn new(secret: impl AsRef<[u8]>) -> Result<Self, AppError> {
        let key = secret.as_ref().to_vec();
        if key.len() < 16 {
            return Err(AppError::Configuration(
                "webhook secret must be at least 16 bytes".to_owned(),
            ));
        }
        Ok(Self { key })
    }

    /// Signs `request` in place, overwriting `signature`.
    pub fn sign(&self, request: &mut ResultRequest) -> Result<(), AppError> {
        request.signature = self.signature(request)?;
        Ok(())
    }

    /// Computes the hex signature without mutating the request.
    pub fn signature(&self, request: &ResultRequest) -> Result<String, AppError> {
        let mut mac = self.mac()?;
        self.feed(&mut mac, "task_id", &request.task_id);
        self.feed(
            &mut mac,
            "success",
            if request.success { "true" } else { "false" },
        );
        self.feed(&mut mac, "output_ciphertext", &request.output_ciphertext);
        self.feed(&mut mac, "output_key_id", &request.output_key_id);
        match request.control_token.as_ref() {
            Some(token) => self.feed_token(&mut mac, token),
            None => self.feed(&mut mac, "control_token", "none"),
        }
        Ok(hex::encode(mac.finalize().into_bytes()))
    }

    /// Verifies `request.signature` against the canonical form.
    pub fn verify(&self, request: &ResultRequest) -> Result<(), AppError> {
        let supplied = hex::decode(&request.signature)
            .map_err(|_| AppError::unauthorized("webhook signature is not valid hex"))?;
        let mut mac = self.mac()?;
        self.feed(&mut mac, "task_id", &request.task_id);
        self.feed(
            &mut mac,
            "success",
            if request.success { "true" } else { "false" },
        );
        self.feed(&mut mac, "output_ciphertext", &request.output_ciphertext);
        self.feed(&mut mac, "output_key_id", &request.output_key_id);
        match request.control_token.as_ref() {
            Some(token) => self.feed_token(&mut mac, token),
            None => self.feed(&mut mac, "control_token", "none"),
        }
        mac.verify_slice(&supplied)
            .map_err(|_| AppError::unauthorized("webhook signature mismatch"))
    }

    fn mac(&self) -> Result<Hmac<Sha256>, AppError> {
        Hmac::<Sha256>::new_from_slice(&self.key)
            .map_err(|_| AppError::internal("webhook key is unusable"))
    }

    fn feed(&self, mac: &mut Hmac<Sha256>, label: &str, value: &str) {
        let length = u64::try_from(value.len()).unwrap_or(u64::MAX);
        mac.update(label.as_bytes());
        mac.update(&length.to_be_bytes());
        mac.update(value.as_bytes());
    }

    fn feed_optional(&self, mac: &mut Hmac<Sha256>, label: &str, value: Option<&str>) {
        match value {
            Some(text) => {
                self.feed(mac, label, "some");
                self.feed(mac, label, text);
            }
            None => self.feed(mac, label, "none"),
        }
    }

    fn feed_token(&self, mac: &mut Hmac<Sha256>, token: &ControlToken) {
        let branch_id = token.branch_id.map(|value| value.to_string());
        self.feed_optional(mac, "branch_id", branch_id.as_deref());
        let branch_count = token.branch_count.map(|value| value.to_string());
        self.feed_optional(mac, "branch_count", branch_count.as_deref());
        let continue_loop = token.continue_loop.map(|value| {
            if value {
                "true".to_owned()
            } else {
                "false".to_owned()
            }
        });
        self.feed_optional(mac, "continue_loop", continue_loop.as_deref());
        self.feed_optional(mac, "error_code", token.error_code.as_deref());
        self.feed(mac, "token_mac", &token.mac);
    }
}

#[cfg(test)]
mod tests {
    use contracts::{ControlToken, ResultRequest};

    use super::WebhookSigner;

    const SECRET: &str = "webhook-secret-0123456789";

    fn request() -> ResultRequest {
        ResultRequest {
            task_id: "task-1".to_owned(),
            success: true,
            output_ciphertext: "out-cipher".to_owned(),
            output_key_id: "out-key".to_owned(),
            control_token: Some(ControlToken {
                branch_id: Some(2),
                branch_count: Some(3),
                continue_loop: Some(false),
                error_code: None,
                mac: "ab".repeat(32),
            }),
            signature: String::new(),
        }
    }

    #[test]
    fn sign_then_verify_round_trips() {
        let signer = WebhookSigner::new(SECRET).expect("signer");
        let mut signed = request();
        signer.sign(&mut signed).expect("sign");

        assert!(!signed.signature.is_empty());
        assert!(signer.verify(&signed).is_ok());
    }

    #[test]
    fn tampered_ciphertext_is_rejected() {
        let signer = WebhookSigner::new(SECRET).expect("signer");
        let mut signed = request();
        signer.sign(&mut signed).expect("sign");
        signed.output_ciphertext = "other-cipher".to_owned();

        assert!(signer.verify(&signed).is_err());
    }

    #[test]
    fn tampered_control_token_is_rejected() {
        let signer = WebhookSigner::new(SECRET).expect("signer");
        let mut signed = request();
        signer.sign(&mut signed).expect("sign");
        if let Some(token) = signed.control_token.as_mut() {
            token.branch_id = Some(0);
        }

        assert!(signer.verify(&signed).is_err());
    }

    #[test]
    fn missing_control_token_changes_the_signature() {
        let signer = WebhookSigner::new(SECRET).expect("signer");
        let mut signed = request();
        signer.sign(&mut signed).expect("sign");
        signed.control_token = None;

        assert!(signer.verify(&signed).is_err());
    }

    #[test]
    fn wrong_secret_is_rejected() {
        let signer = WebhookSigner::new(SECRET).expect("signer");
        let other = WebhookSigner::new("another-secret-9876543210").expect("signer");
        let mut signed = request();
        signer.sign(&mut signed).expect("sign");

        assert!(other.verify(&signed).is_err());
    }

    #[test]
    fn malformed_signature_is_rejected() {
        let signer = WebhookSigner::new(SECRET).expect("signer");
        let mut signed = request();
        signed.signature = "not hex".to_owned();

        assert!(signer.verify(&signed).is_err());
    }

    #[test]
    fn short_secret_is_rejected() {
        assert!(WebhookSigner::new("short").is_err());
    }
}
