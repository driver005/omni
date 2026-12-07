use std::sync::Arc;

use async_trait::async_trait;
use connector::{
    Connector, ConnectorError, ConnectorManifest, ConnectorRequest, ConnectorResponse,
    HttpTransport,
};
use serde_json::{Map, Value, json};

use crate::shift4_connector_builder::Shift4ConnectorBuilder;

/// Shift4 API root used when `SHIFT4_BASE_URL` is unset.
pub const DEFAULT_SHIFT4_BASE_URL: &str = "https://api.shift4.com";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["USD", "EUR", "GBP", "CAD"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["US", "CA", "GB", "DE"];

/// Description sent when the request metadata does not provide one.
const DEFAULT_DESCRIPTION: &str = "Omni payment";

/// Shift4 connector over the provider-neutral [`Connector`] surface.
///
/// The secret key is never serialized or logged; [`std::fmt::Debug`] redacts it. Every call
/// carries the caller's idempotency key as the `Idempotency-Key` header and inside the charge
/// metadata.
pub struct Shift4Connector {
    manifest: ConnectorManifest,
    base_url: String,
    secret_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl Shift4Connector {
    /// Starts a builder with the required secret key.
    #[must_use]
    pub fn builder(secret_key: impl Into<String>) -> Shift4ConnectorBuilder {
        Shift4ConnectorBuilder::new(secret_key)
    }

    /// Builds a connector from `SHIFT4_SECRET_KEY`, `SHIFT4_BASE_URL`, and `SHIFT4_SANDBOX`.
    ///
    /// `SHIFT4_SANDBOX=true` marks the manifest as a sandbox; every other value keeps it
    /// disabled because the default base URL is the live API. A missing or empty secret is
    /// rejected.
    pub fn from_env() -> Result<Self, ConnectorError> {
        let secret_key = std::env::var("SHIFT4_SECRET_KEY").map_err(|_| {
            ConnectorError::new("missing_secret_key", "SHIFT4_SECRET_KEY is required", false)
        })?;
        let base_url = std::env::var("SHIFT4_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_SHIFT4_BASE_URL.to_owned());
        let sandbox = std::env::var("SHIFT4_SANDBOX")
            .map(|value| value.eq_ignore_ascii_case("true") || value == "1")
            .unwrap_or(false);
        Self::builder(secret_key)
            .base_url(base_url)
            .sandbox(sandbox)
            .build()
    }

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
            ("Idempotency-Key".to_owned(), idempotency_key.to_owned()),
            ("Content-Type".to_owned(), "application/json".to_owned()),
        ]
    }

    async fn post(
        &self,
        path: &str,
        headers: Vec<(String, String)>,
        body: Value,
    ) -> Result<ConnectorResponse, ConnectorError> {
        let (status, response) = self
            .transport
            .post_json(&self.endpoint(path), &headers, body)
            .await?;
        self.response(status, response)
    }

    fn response(&self, status: u16, body: Value) -> Result<ConnectorResponse, ConnectorError> {
        if !(200..300).contains(&status) {
            return Err(ConnectorError::from_provider_response(status, &body));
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

    fn description(&self, request: &ConnectorRequest) -> String {
        request
            .metadata
            .get("description")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| DEFAULT_DESCRIPTION.to_owned(), str::to_owned)
    }

    fn charge_body(&self, request: &ConnectorRequest) -> Value {
        let mut card = Map::new();
        card.insert(
            "token".to_owned(),
            json!(request.payment_method_token.clone()),
        );
        let mut metadata = Map::new();
        metadata.insert(
            "idempotency_key".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        json!({
            "amount": request.amount_minor,
            "currency": request.currency,
            "card": Value::Object(card),
            "description": self.description(request),
            "metadata": Value::Object(metadata),
        })
    }

    fn refund_body(&self, request: &ConnectorRequest) -> Value {
        json!({
            "chargeId": request.payment_method_token,
            "amount": request.amount_minor,
        })
    }

    fn require_amount(&self, request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }

    fn charge_path(reference: &str) -> String {
        format!("/charges/{reference}")
    }

    fn override_headers(&self, idempotency_key: &str, method: &str) -> Vec<(String, String)> {
        let mut headers = self.headers(idempotency_key);
        headers.push(("X-HTTP-Method-Override".to_owned(), method.to_owned()));
        headers
    }
}

#[async_trait]
impl Connector for Shift4Connector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        let headers = self.headers(&request.idempotency_key);
        self.post("/charges", headers, self.charge_body(request))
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
        let headers = self.headers(&request.idempotency_key);
        let path = format!(
            "{}/capture",
            Self::charge_path(&request.payment_method_token)
        );
        self.post(&path, headers, json!({})).await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let headers = self.override_headers(&request.idempotency_key, "DELETE");
        self.post(
            &Self::charge_path(&request.payment_method_token),
            headers,
            json!({}),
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
        let headers = self.headers(&request.idempotency_key);
        self.post("/refunds", headers, self.refund_body(request))
            .await
    }
}

impl std::fmt::Debug for Shift4Connector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Shift4Connector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("secret_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use connector::{Capability, Connector, ConnectorError, ConnectorRequest, HttpTransport};
    use serde_json::{Value, json};

    use super::Shift4Connector;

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

    fn connector(transport: Arc<FakeTransport>) -> Shift4Connector {
        Shift4Connector::builder("sk_shift4_secret")
            .base_url("https://api.shift4.test/")
            .sandbox(false)
            .transport(transport)
            .build()
            .expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "USD", "tok_card")
            .with_metadata(json!({"order": "42", "description": "Order 42"}))
    }

    fn success() -> (u16, Value) {
        (200, json!({"id": "ch_123", "status": "successful"}))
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

        assert_eq!(manifest.id(), "shift4");
        assert_eq!(manifest.display_name(), "Shift4");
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
    async fn authorize_posts_shift4_charge_shape() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "ch_123");
        assert_eq!(response.status, "successful");

        let call = transport.last();
        assert_eq!(call.url, "https://api.shift4.test/charges");
        assert_eq!(call.body["amount"], 1_000);
        assert_eq!(call.body["currency"], "USD");
        assert_eq!(call.body["card"]["token"], "tok_card");
        assert_eq!(call.body["description"], "Order 42");
        assert_eq!(call.body["metadata"]["idempotency_key"], "idem-1");
        assert_eq!(
            header(&call, "Authorization"),
            Some("Bearer sk_shift4_secret".to_owned())
        );
        assert_eq!(header(&call, "Idempotency-Key"), Some("idem-1".to_owned()));
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
    }

    #[tokio::test]
    async fn capture_uses_charge_capture_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "USD", "ch_123");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(call.url, "https://api.shift4.test/charges/ch_123/capture");
        assert_eq!(header(&call, "Idempotency-Key"), Some("idem-2".to_owned()));
    }

    #[tokio::test]
    async fn void_uses_method_override_on_charge_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "ch_123");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(call.url, "https://api.shift4.test/charges/ch_123");
        assert_eq!(
            header(&call, "X-HTTP-Method-Override"),
            Some("DELETE".to_owned())
        );
    }

    #[tokio::test]
    async fn refund_posts_charge_id_and_amount() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "rf_123", "status": "successful"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "ch_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "rf_123");
        let call = transport.last();
        assert_eq!(call.url, "https://api.shift4.test/refunds");
        assert_eq!(call.body["chargeId"], "ch_123");
        assert_eq!(call.body["amount"], 250);
    }

    #[tokio::test]
    async fn payout_is_unsupported() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(transport);

        let error = connector.payout(&request()).await.expect_err("payout");
        assert_eq!(error.code(), "unsupported_operation");
    }

    #[tokio::test]
    async fn maps_shift4_error_json() {
        let transport = Arc::new(FakeTransport::new(
            402,
            json!({"error": {"type": "card_error", "message": "Card declined", "code": "card_declined"}}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("declined");
        assert_eq!(error.code(), "card_declined");
        assert_eq!(error.message(), "Card declined");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn error_code_falls_back_to_type() {
        let transport = Arc::new(FakeTransport::new(
            400,
            json!({"error": {"type": "invalid_request", "message": "bad request"}}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "invalid_request");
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
        let request = ConnectorRequest::new("", 1_000, "USD", "tok_card");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(200, json!({"status": "successful"})));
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
        assert!(!rendered.contains("sk_shift4_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
