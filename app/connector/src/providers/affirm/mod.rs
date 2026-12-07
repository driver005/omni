use crate::credential_field::CredentialField;
use crate::credentials::Credentials;
use crate::operation::Operation;
use crate::provider::Provider;
use std::sync::Arc;

use crate::core::{
    Connector, ConnectorError, ConnectorManifest, ConnectorRequest, ConnectorResponse,
    HttpTransport,
};
use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

/// Affirm sandbox API root used when `AFFIRM_BASE_URL` is unset.
pub const DEFAULT_AFFIRM_BASE_URL: &str = "https://sandbox.affirm.com/api/v1";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["USD"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["US", "CA"];

/// Affirm connector over the provider-neutral [`Connector`] surface.
///
/// The private key is never serialized or logged; [`std::fmt::Debug`] redacts it. Every call
/// authenticates with HTTP Basic credentials built from the public and private keys and
/// carries the caller's idempotency key as `order_id`.
pub struct AffirmConnector {
    manifest: ConnectorManifest,
    base_url: String,
    public_key: String,
    private_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl AffirmConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        public_key: String,
        private_key: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            public_key,
            private_key,
            transport,
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn headers(&self, idempotency_key: &str) -> Vec<(String, String)> {
        let credentials = STANDARD.encode(format!("{}:{}", self.public_key, self.private_key));
        vec![
            ("Authorization".to_owned(), format!("Basic {credentials}")),
            ("Idempotency-Key".to_owned(), idempotency_key.to_owned()),
            ("Content-Type".to_owned(), "application/json".to_owned()),
        ]
    }

    async fn post(
        &self,
        path: &str,
        request: &ConnectorRequest,
        body: Value,
    ) -> Result<ConnectorResponse, ConnectorError> {
        let (status, response) = self
            .transport
            .post_json(
                &self.endpoint(path),
                &self.headers(&request.idempotency_key),
                body,
            )
            .await?;
        self.response(status, response)
    }

    fn response(&self, status: u16, body: Value) -> Result<ConnectorResponse, ConnectorError> {
        if !(200..300).contains(&status) {
            return Err(Self::provider_error(status, &body));
        }
        let reference = body
            .get("id")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "invalid_provider_response",
                    "provider response is missing an id",
                    false,
                )
            })?;
        let provider_status = body
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        Ok(ConnectorResponse::new(
            reference.to_owned(),
            provider_status.to_owned(),
            body,
        ))
    }

    fn provider_error(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let code = body
            .get("status")
            .and_then(Self::scalar_text)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| format!("http_{status}"));
        let message = body
            .get("message")
            .and_then(Value::as_str)
            .map_or_else(|| format!("provider returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }

    fn scalar_text(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(flag) => Some(flag.to_string()),
            Value::Null | Value::Array(_) | Value::Object(_) => None,
        }
    }

    fn transaction_body(&self, request: &ConnectorRequest) -> Value {
        json!({
            "merchant": {
                "public_api_key": self.public_key,
            },
            "order_id": request.idempotency_key,
            "amount": request.amount_minor,
            "currency": request.currency,
            "metadata": {
                "payment_method_token": request.payment_method_token,
            },
        })
    }

    fn transaction_path(reference: &str) -> String {
        format!("/transactions/{reference}")
    }

    fn require_amount(&self, request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl Connector for AffirmConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        self.post("/transactions", request, self.transaction_body(request))
            .await
    }

    async fn capture(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        if request.amount_minor < 0 {
            return Err(ConnectorError::invalid_request(
                "capture amount must not be negative",
            ));
        }
        let path = format!(
            "{}/capture",
            Self::transaction_path(&request.payment_method_token)
        );
        self.post(&path, request, json!({})).await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let path = format!(
            "{}/void",
            Self::transaction_path(&request.payment_method_token)
        );
        self.post(&path, request, json!({})).await
    }

    async fn refund(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        if request.amount_minor < 0 {
            return Err(ConnectorError::invalid_request(
                "refund amount must not be negative",
            ));
        }
        let path = format!(
            "{}/refund",
            Self::transaction_path(&request.payment_method_token)
        );
        self.post(&path, request, json!({})).await
    }
}

impl std::fmt::Debug for AffirmConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AffirmConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("public_key", &self.public_key)
            .field("private_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Affirm provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Affirm;

impl Affirm {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<AffirmConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_AFFIRM_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let public_key = credentials.required("public_key")?.to_owned();
        let private_key = credentials.required("private_key")?.to_owned();
        Ok(AffirmConnector::assemble(
            manifest,
            base_url,
            public_key,
            private_key,
            transport,
        ))
    }
}

impl Provider for Affirm {
    const ID: &'static str = "affirm";
    const DISPLAY_NAME: &'static str = "Affirm";
    const OPERATIONS: &'static [Operation] = &[
        Operation::Authorize,
        Operation::Capture,
        Operation::Void,
        Operation::Refund,
    ];
    const CURRENCIES: &'static [&'static str] = CURRENCIES;
    const COUNTRIES: &'static [&'static str] = COUNTRIES;
    const CREDENTIALS: &'static [CredentialField] = &[
        CredentialField::plain("public_key", &["AFFIRM_PUBLIC_KEY"]).required(),
        CredentialField::secret("private_key", &["AFFIRM_PRIVATE_KEY"]),
        CredentialField::url("base_url", &["AFFIRM_BASE_URL"]).default(DEFAULT_AFFIRM_BASE_URL),
        CredentialField::flag("sandbox", &["AFFIRM_SANDBOX"]),
    ];

    fn build(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<Arc<dyn Connector>, ConnectorError> {
        Ok(Arc::new(Self::from_credentials(credentials, transport)?))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use crate::core::{Capability, Connector, ConnectorError, ConnectorRequest, HttpTransport};
    use async_trait::async_trait;
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use serde_json::{Value, json};

    use super::{Affirm, AffirmConnector};
    use crate::credentials::Credentials;

    #[derive(Debug, Clone)]
    struct Call {
        url: String,
        headers: Vec<(String, String)>,
        body: Value,
    }

    #[derive(Debug)]
    struct FakeTransport {
        calls: Mutex<Vec<Call>>,
        response: Mutex<(u16, Value)>,
    }

    impl FakeTransport {
        fn new(status: u16, body: Value) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                response: Mutex::new((status, body)),
            }
        }

        fn last(&self) -> Call {
            self.calls
                .lock()
                .expect("calls")
                .last()
                .cloned()
                .expect("one call")
        }

        fn count(&self) -> usize {
            self.calls.lock().expect("calls").len()
        }
    }

    #[async_trait]
    impl HttpTransport for FakeTransport {
        async fn post_json(
            &self,
            url: &str,
            headers: &[(String, String)],
            body: Value,
        ) -> Result<(u16, Value), ConnectorError> {
            self.calls.lock().expect("calls").push(Call {
                url: url.to_owned(),
                headers: headers.to_vec(),
                body,
            });
            let response = self.response.lock().expect("response").clone();
            Ok(response)
        }
    }

    fn credentials() -> Credentials {
        let mut credentials = Credentials::new();
        credentials.insert("public_key", "affirm_public", false);
        credentials.insert("private_key", "affirm_private_secret", true);
        credentials.insert("base_url", "https://sandbox.affirm.test/api/v1", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> AffirmConnector {
        Affirm::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 2_500, "USD", "pm_affirm_token")
            .with_metadata(json!({"order": "42"}))
    }

    fn success() -> (u16, Value) {
        (200, json!({"id": "txn_123", "status": "authorized"}))
    }

    fn header(call: &Call, name: &str) -> Option<String> {
        call.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }

    #[test]
    fn manifest_advertises_payment_operations_without_payout() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "affirm");
        assert_eq!(manifest.display_name(), "Affirm");
        for capability in [
            Capability::Authorize,
            Capability::Capture,
            Capability::Void,
            Capability::Refund,
        ] {
            assert!(manifest.supports(capability), "missing {capability}");
        }
        assert!(!manifest.supports(Capability::Payout));
    }

    #[tokio::test]
    async fn authorize_posts_affirm_transaction_shape_with_basic_auth() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "txn_123");
        assert_eq!(response.status, "authorized");

        let call = transport.last();
        assert_eq!(call.url, "https://sandbox.affirm.test/api/v1/transactions");
        assert_eq!(call.body["merchant"]["public_api_key"], "affirm_public");
        assert_eq!(call.body["order_id"], "idem-1");
        assert_eq!(call.body["amount"], 2_500);
        assert_eq!(call.body["currency"], "USD");
        assert_eq!(
            call.body["metadata"]["payment_method_token"],
            "pm_affirm_token"
        );
        let expected = format!(
            "Basic {}",
            STANDARD.encode("affirm_public:affirm_private_secret")
        );
        assert_eq!(header(&call, "Authorization"), Some(expected));
        assert_eq!(header(&call, "Idempotency-Key"), Some("idem-1".to_owned()));
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
    }

    #[tokio::test]
    async fn capture_uses_transaction_capture_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 0, "USD", "txn_123");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://sandbox.affirm.test/api/v1/transactions/txn_123/capture"
        );
    }

    #[tokio::test]
    async fn void_uses_transaction_void_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "txn_123");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://sandbox.affirm.test/api/v1/transactions/txn_123/void"
        );
    }

    #[tokio::test]
    async fn refund_uses_transaction_refund_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "txn_refund", "status": "refunded"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "txn_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "txn_refund");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://sandbox.affirm.test/api/v1/transactions/txn_123/refund"
        );
    }

    #[tokio::test]
    async fn payout_is_unsupported() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(transport);

        let error = connector.payout(&request()).await.expect_err("payout");
        assert_eq!(error.code(), "unsupported_operation");
    }

    #[tokio::test]
    async fn maps_affirm_error_json() {
        let transport = Arc::new(FakeTransport::new(
            402,
            json!({"status": "declined", "message": "Transaction declined", "details": "insufficient funds"}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("declined");
        assert_eq!(error.code(), "declined");
        assert_eq!(error.message(), "Transaction declined");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn error_code_falls_back_to_http_status() {
        let transport = Arc::new(FakeTransport::new(400, json!({"message": "bad request"})));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "http_400");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn classifies_retryable_provider_statuses() {
        for status in [429, 500, 503] {
            let transport = Arc::new(FakeTransport::new(status, json!({})));
            let connector = connector(transport);
            let error = connector.authorize(&request()).await.expect_err("status");
            assert!(error.retryable(), "status {status} should be retryable");
        }
        let transport = Arc::new(FakeTransport::new(400, json!({})));
        let connector = connector(transport);
        let error = connector.authorize(&request()).await.expect_err("status");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn rejects_invalid_request_before_calling_provider() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("", 2_500, "USD", "pm_affirm_token");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(200, json!({"status": "authorized"})));
        let connector = connector(transport);
        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing id");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_private_key() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("affirm_private_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
