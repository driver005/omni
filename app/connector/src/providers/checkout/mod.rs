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
use serde_json::{Map, Value, json};

/// Checkout.com API root used when `CHECKOUT_BASE_URL` is unset.
pub const DEFAULT_CHECKOUT_BASE_URL: &str = "https://api.sandbox.checkout.com";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["USD", "EUR", "GBP"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["US", "GB", "DE", "FR", "NL"];

/// Checkout.com connector over the provider-neutral [`Connector`] surface.
///
/// The secret key is never serialized or logged; [`std::fmt::Debug`] redacts it. Every
/// call carries the caller's idempotency key as the Checkout `reference` and as the
/// `Cko-Idempotency-Key` header.
pub struct CheckoutConnector {
    manifest: ConnectorManifest,
    base_url: String,
    secret_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl CheckoutConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        secret_key: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            secret_key,
            transport,
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn headers(&self, idempotency_key: &str) -> Vec<(String, String)> {
        vec![
            (
                "Authorization".to_owned(),
                format!("Bearer {}", self.secret_key),
            ),
            ("Cko-Idempotency-Key".to_owned(), idempotency_key.to_owned()),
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
            .get("errorCode")
            .and_then(Value::as_str)
            .or_else(|| body.get("errorType").and_then(Value::as_str))
            .map(str::to_owned)
            .or_else(|| body.get("status").and_then(Self::scalar_text))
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

    fn metadata(&self, request: &ConnectorRequest) -> Option<Value> {
        let values = request.metadata.as_object()?;
        let mut object = Map::new();
        for (key, value) in values {
            if let Some(text) = Self::scalar_text(value) {
                object.insert(key.clone(), Value::String(text));
            }
        }
        (!object.is_empty()).then_some(Value::Object(object))
    }

    fn source(request: &ConnectorRequest) -> Value {
        json!({
            "type": "token",
            "token": request.payment_method_token,
        })
    }

    fn payment_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        body.insert("amount".to_owned(), json!(request.amount_minor));
        body.insert("currency".to_owned(), json!(request.currency));
        body.insert("source".to_owned(), Self::source(request));
        body.insert(
            "reference".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        if let Some(metadata) = self.metadata(request) {
            body.insert("metadata".to_owned(), metadata);
        }
        Value::Object(body)
    }

    fn amount_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        if request.amount_minor > 0 {
            body.insert("amount".to_owned(), json!(request.amount_minor));
        }
        body.insert(
            "reference".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        if let Some(metadata) = self.metadata(request) {
            body.insert("metadata".to_owned(), metadata);
        }
        Value::Object(body)
    }

    fn reference_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        body.insert(
            "reference".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        Value::Object(body)
    }

    fn require_amount(&self, request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }

    fn payment_path(reference: &str, action: &str) -> String {
        format!("/payments/{reference}/{action}")
    }
}

#[async_trait]
impl Connector for CheckoutConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        self.post("/payments", request, self.payment_body(request))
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
        self.post(
            &Self::payment_path(&request.payment_method_token, "captures"),
            request,
            self.amount_body(request),
        )
        .await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.post(
            &Self::payment_path(&request.payment_method_token, "voids"),
            request,
            self.reference_body(request),
        )
        .await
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
        self.post(
            &Self::payment_path(&request.payment_method_token, "refunds"),
            request,
            self.amount_body(request),
        )
        .await
    }

    async fn payout(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        self.post("/payouts", request, self.payment_body(request))
            .await
    }
}

impl std::fmt::Debug for CheckoutConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CheckoutConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("secret_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Checkout.com provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Checkout;

impl Checkout {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<CheckoutConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_CHECKOUT_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let secret_key = credentials.required("secret_key")?.to_owned();
        Ok(CheckoutConnector::assemble(
            manifest, base_url, secret_key, transport,
        ))
    }
}

impl Provider for Checkout {
    const ID: &'static str = "checkout";
    const DISPLAY_NAME: &'static str = "Checkout.com";
    const OPERATIONS: &'static [Operation] = &[
        Operation::Authorize,
        Operation::Capture,
        Operation::Void,
        Operation::Refund,
        Operation::Payout,
    ];
    const CURRENCIES: &'static [&'static str] = CURRENCIES;
    const COUNTRIES: &'static [&'static str] = COUNTRIES;
    const CREDENTIALS: &'static [CredentialField] = &[
        CredentialField::secret("secret_key", &["CHECKOUT_SECRET_KEY", "CHECKOUT_API_KEY"]),
        CredentialField::url("base_url", &["CHECKOUT_BASE_URL"]).default(DEFAULT_CHECKOUT_BASE_URL),
        CredentialField::flag("sandbox", &["CHECKOUT_SANDBOX"]),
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
    use serde_json::{Value, json};

    use super::{Checkout, CheckoutConnector};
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
        credentials.insert("secret_key", "cko_secret_key", true);
        credentials.insert("base_url", "https://api.sandbox.checkout.test", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> CheckoutConnector {
        Checkout::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "USD", "tok_visa")
            .with_metadata(json!({"order": "42", "attempt": 2}))
    }

    fn success() -> (u16, Value) {
        (200, json!({"id": "pay_123", "status": "authorized"}))
    }

    fn header(call: &Call, name: &str) -> Option<String> {
        call.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }

    #[test]
    fn manifest_advertises_payment_operations() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "checkout");
        assert_eq!(manifest.display_name(), "Checkout.com");
        assert!(manifest.sandbox());
        assert_eq!(manifest.currencies(), ["USD", "EUR", "GBP"]);
        assert_eq!(manifest.countries(), ["US", "GB", "DE", "FR", "NL"]);
        for capability in [
            Capability::Authorize,
            Capability::Capture,
            Capability::Void,
            Capability::Refund,
            Capability::Payout,
        ] {
            assert!(manifest.supports(capability), "missing {capability}");
        }
    }

    #[tokio::test]
    async fn authorize_posts_checkout_payment_shape() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "pay_123");
        assert_eq!(response.status, "authorized");

        let call = transport.last();
        assert_eq!(call.url, "https://api.sandbox.checkout.test/payments");
        assert_eq!(call.body["amount"], 1_000);
        assert_eq!(call.body["currency"], "USD");
        assert_eq!(call.body["source"]["type"], "token");
        assert_eq!(call.body["source"]["token"], "tok_visa");
        assert_eq!(call.body["reference"], "idem-1");
        assert_eq!(call.body["metadata"]["order"], "42");
        assert_eq!(call.body["metadata"]["attempt"], "2");
        assert_eq!(
            header(&call, "Authorization"),
            Some("Bearer cko_secret_key".to_owned())
        );
        assert_eq!(
            header(&call, "Cko-Idempotency-Key"),
            Some("idem-1".to_owned())
        );
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
    }

    #[tokio::test]
    async fn capture_uses_payment_captures_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "USD", "pay_123");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.sandbox.checkout.test/payments/pay_123/captures"
        );
        assert_eq!(call.body["amount"], 500);
        assert_eq!(call.body["reference"], "idem-2");
    }

    #[tokio::test]
    async fn void_uses_voids_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "pay_123");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.sandbox.checkout.test/payments/pay_123/voids"
        );
        assert!(call.body.get("amount").is_none());
    }

    #[tokio::test]
    async fn refund_posts_to_refunds() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "ref_123", "status": "succeeded"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "pay_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "ref_123");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.sandbox.checkout.test/payments/pay_123/refunds"
        );
        assert_eq!(call.body["amount"], 250);
    }

    #[tokio::test]
    async fn payout_posts_to_payouts() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "po_123", "status": "pending"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 900, "EUR", "tok_visa");

        let response = connector.payout(&request).await.expect("payout");
        assert_eq!(response.status, "pending");
        let call = transport.last();
        assert_eq!(call.url, "https://api.sandbox.checkout.test/payouts");
        assert_eq!(call.body["currency"], "EUR");
        assert_eq!(call.body["source"]["token"], "tok_visa");
    }

    #[tokio::test]
    async fn maps_checkout_error_json() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({
                "message": "Invalid token",
                "errorCode": "token_invalid",
                "status": 422,
                "errorType": "request_invalid",
            }),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "token_invalid");
        assert_eq!(error.message(), "Invalid token");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn error_code_falls_back_to_error_type() {
        let transport = Arc::new(FakeTransport::new(
            400,
            json!({"message": "bad request", "errorType": "request_invalid"}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "request_invalid");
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
        let transport = Arc::new(FakeTransport::new(404, json!({})));
        let connector = connector(transport);
        let error = connector.authorize(&request()).await.expect_err("status");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn rejects_invalid_request_before_calling_provider() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("", 1_000, "USD", "tok_visa");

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
    fn debug_redacts_the_secret_key() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("cko_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
