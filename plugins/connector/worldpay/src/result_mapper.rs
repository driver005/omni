use std::sync::Arc;

use contracts::{ControlToken, ResultRequest};
use errors::AppError;
use orchestrator::ControlTokenVerifier;
use webhooks::WebhookSigner;

/// Control-plane error code used for every connector-stage failure.
pub const CONNECTOR_ERROR_CODE: &str = "CONNECTOR_ERROR";

/// Builds signed [`ResultRequest`] envelopes for the worker result endpoint.
///
/// Success envelopes carry the encrypted output. Connector failures carry an empty output and
/// a signed control token whose only payload is `CONNECTOR_ERROR`; the provider message is
/// intentionally absent. Both the token MAC and the webhook signature use the deployment
/// secret.
pub struct ResultMapper {
    signer: Arc<WebhookSigner>,
    verifier: Arc<ControlTokenVerifier>,
}

impl ResultMapper {
    /// Builds a mapper from the shared signer and control-token verifier.
    #[must_use]
    pub fn new(signer: Arc<WebhookSigner>, verifier: Arc<ControlTokenVerifier>) -> Self {
        Self { signer, verifier }
    }

    /// Builds and signs a successful result.
    pub fn success(
        &self,
        task_id: &str,
        output_ciphertext: String,
        output_key_id: &str,
    ) -> Result<ResultRequest, AppError> {
        let mut result = ResultRequest {
            task_id: task_id.to_owned(),
            success: true,
            output_ciphertext,
            output_key_id: output_key_id.to_owned(),
            control_token: None,
            signature: String::new(),
        };
        self.signer.sign(&mut result)?;
        Ok(result)
    }

    /// Builds and signs a generic failed result without a control token.
    pub fn failure(&self, task_id: &str, output_key_id: &str) -> Result<ResultRequest, AppError> {
        self.unsigned_failure(task_id, output_key_id, None)
    }

    /// Builds and signs a connector failure carrying `CONNECTOR_ERROR`.
    pub fn connector_failure(
        &self,
        task_id: &str,
        output_key_id: &str,
    ) -> Result<ResultRequest, AppError> {
        let mut token = ControlToken {
            error_code: Some(CONNECTOR_ERROR_CODE.to_owned()),
            ..ControlToken::default()
        };
        self.verifier.sign(&mut token)?;
        self.unsigned_failure(task_id, output_key_id, Some(token))
    }

    fn unsigned_failure(
        &self,
        task_id: &str,
        output_key_id: &str,
        control_token: Option<ControlToken>,
    ) -> Result<ResultRequest, AppError> {
        let mut result = ResultRequest {
            task_id: task_id.to_owned(),
            success: false,
            output_ciphertext: String::new(),
            output_key_id: output_key_id.to_owned(),
            control_token,
            signature: String::new(),
        };
        self.signer.sign(&mut result)?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use contracts::ResultRequest;
    use orchestrator::ControlTokenVerifier;
    use webhooks::WebhookSigner;

    use super::{CONNECTOR_ERROR_CODE, ResultMapper};

    const SECRET: &str = "connector-result-secret-0123";

    fn mapper() -> ResultMapper {
        ResultMapper::new(
            Arc::new(WebhookSigner::new(SECRET).expect("signer")),
            Arc::new(ControlTokenVerifier::new(SECRET).expect("verifier")),
        )
    }

    #[test]
    fn success_envelope_round_trips_through_json_and_signature() {
        let result = mapper()
            .success("task-1", "cipher-output".to_owned(), "key-1")
            .expect("success result");
        let encoded = serde_json::to_string(&result).expect("json");
        let decoded: ResultRequest = serde_json::from_str(&encoded).expect("decode");

        assert!(decoded.success);
        assert_eq!(decoded.output_ciphertext, "cipher-output");
        assert_eq!(decoded.output_key_id, "key-1");
        assert!(decoded.control_token.is_none());
        assert!(
            WebhookSigner::new(SECRET)
                .expect("signer")
                .verify(&decoded)
                .is_ok()
        );
    }

    #[test]
    fn connector_failure_sets_stable_error_code() {
        let result = mapper()
            .connector_failure("task-1", "key-1")
            .expect("failure result");

        assert!(!result.success);
        assert!(result.output_ciphertext.is_empty());
        let token = result.control_token.as_ref().expect("control token");
        assert_eq!(token.error_code.as_deref(), Some(CONNECTOR_ERROR_CODE));

        let encoded = serde_json::to_string(&result).expect("json");
        assert!(encoded.contains(CONNECTOR_ERROR_CODE));
        assert!(
            WebhookSigner::new(SECRET)
                .expect("signer")
                .verify(&result)
                .is_ok()
        );
        assert!(
            ControlTokenVerifier::new(SECRET)
                .expect("verifier")
                .verify(token)
                .is_ok()
        );
    }

    #[test]
    fn generic_failure_has_no_control_token() {
        let result = mapper().failure("task-1", "key-1").expect("failure");
        assert!(!result.success);
        assert!(result.control_token.is_none());
    }
}
