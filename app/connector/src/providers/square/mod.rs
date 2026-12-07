use crate::credential_field::CredentialField;
mod error;
use crate::credentials::Credentials;
use crate::operation::Operation;
use crate::provider::Provider;
use std::sync::Arc;

use crate::core::{
    Connector, ConnectorError, ConnectorManifest, ConnectorRequest, ConnectorResponse,
    HttpTransport,
};
use async_trait::async_trait;
use serde_json::{Value, json};

use crate::providers::square::error::SquareError;

/// Square API root used when `SQUARE_BASE_URL` is unset.
pub const DEFAULT_SQUARE_BASE_URL: &str = "https://connect.squareup.com";

/// Pinned Square API version sent with every request.
pub const SQUARE_VERSION: &str = "2025-01-23";

/// Currencies the connector advertises.
pub(crate) const CURRENCIES: &[&str] = &[
    "USD", "CAD", "GBP", "AUD", "JPY", "EUR", "NZD", "SGD", "HKD", "CHF", "SEK", "NOK", "DKK",
];

/// Countries with standard Square availability.
pub(crate) const COUNTRIES: &[&str] = &[
    "US", "CA", "GB", "AU", "JP", "IE", "FR", "ES", "NZ", "SG", "HK",
];

/// Square connector over the provider-neutral [`Connector`] surface.
///
/// The access token is never serialized or logged; [`std::fmt::Debug`] redacts it. Bodies are
/// JSON, every request pins [`SQUARE_VERSION`], and writes carry the caller's idempotency key.
pub struct SquareConnector {
    manifest: ConnectorManifest,
    base_url: String,
    access_token: String,
    transport: Arc<dyn HttpTransport>,
}

impl SquareConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        access_token: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            access_token,
            transport,
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn headers(&self) -> Vec<(String, String)> {
        vec![
            (
                "Authorization".to_owned(),
                format!("Bearer {}", self.access_token),
            ),
            ("Square-Version".to_owned(), SQUARE_VERSION.to_owned()),
            ("Content-Type".to_owned(), "application/json".to_owned()),
        ]
    }

    async fn post(&self, path: &str, body: Value) -> Result<(u16, Value), ConnectorError> {
        self.transport
            .post_json(&self.endpoint(path), &self.headers(), body)
            .await
    }

    fn response(
        &self,
        status: u16,
        body: Value,
        resource: &str,
    ) -> Result<ConnectorResponse, ConnectorError> {
        if !(200..300).contains(&status) {
            return Err(SquareError::from_response(status, &body));
        }
        let object = body.get(resource).filter(|value| value.is_object());
        let reference = object
            .and_then(|value| value.get("id"))
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "invalid_provider_response",
                    format!("provider response is missing {resource}.id"),
                    false,
                )
            })?;
        let provider_status = object
            .and_then(|value| value.get("status"))
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        Ok(ConnectorResponse::new(
            reference.to_owned(),
            provider_status.to_owned(),
            body,
        ))
    }

    fn amount_money(&self, request: &ConnectorRequest) -> Value {
        json!({
            "amount": request.amount_minor,
            "currency": request.currency.to_ascii_uppercase(),
        })
    }

    fn reference_id(&self, request: &ConnectorRequest) -> String {
        request
            .metadata
            .get("reference_id")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| request.idempotency_key.clone(), str::to_owned)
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
        format!("/v2/payments/{reference}/{action}")
    }
}

#[async_trait]
impl Connector for SquareConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        let body = json!({
            "source_id": request.payment_method_token,
            "amount_money": self.amount_money(request),
            "idempotency_key": request.idempotency_key,
            "reference_id": self.reference_id(request),
        });
        let (status, body) = self.post("/v2/payments", body).await?;
        self.response(status, body, "payment")
    }

    async fn capture(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let (status, body) = self
            .post(
                &Self::payment_path(&request.payment_method_token, "complete"),
                json!({}),
            )
            .await?;
        self.response(status, body, "payment")
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let (status, body) = self
            .post(
                &Self::payment_path(&request.payment_method_token, "cancel"),
                json!({}),
            )
            .await?;
        self.response(status, body, "payment")
    }

    async fn refund(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        let body = json!({
            "payment_id": request.payment_method_token,
            "amount_money": self.amount_money(request),
            "idempotency_key": request.idempotency_key,
        });
        let (status, body) = self.post("/v2/refunds", body).await?;
        self.response(status, body, "refund")
    }

    async fn payout(
        &self,
        _request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        Err(ConnectorError::unsupported("payout"))
    }
}

impl std::fmt::Debug for SquareConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SquareConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("access_token", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Square provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Square;

impl Square {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<SquareConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_SQUARE_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let access_token = credentials.required("access_token")?.to_owned();
        Ok(SquareConnector::assemble(
            manifest,
            base_url,
            access_token,
            transport,
        ))
    }
}

impl Provider for Square {
    const ID: &'static str = "square";
    const DISPLAY_NAME: &'static str = "Square";
    const OPERATIONS: &'static [Operation] = &[
        Operation::Authorize,
        Operation::Capture,
        Operation::Void,
        Operation::Refund,
    ];
    const CURRENCIES: &'static [&'static str] = CURRENCIES;
    const COUNTRIES: &'static [&'static str] = COUNTRIES;
    const CREDENTIALS: &'static [CredentialField] = &[
        CredentialField::secret("access_token", &["SQUARE_ACCESS_TOKEN"]),
        CredentialField::url("base_url", &["SQUARE_BASE_URL"]).default(DEFAULT_SQUARE_BASE_URL),
        CredentialField::flag("sandbox", &["SQUARE_SANDBOX"]),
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

    use crate::core::{
        Capability, Connector, ConnectorError, ConnectorRequest, ConnectorResponse, HttpTransport,
    };
    use async_trait::async_trait;
    use serde_json::{Value, json};

    use super::{DEFAULT_SQUARE_BASE_URL, SQUARE_VERSION, Square, SquareConnector};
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

    const TOKEN: &str = "sq0atp-secret-token";

    fn credentials() -> Credentials {
        let mut credentials = Credentials::new();
        credentials.insert("access_token", TOKEN, true);
        credentials.insert("base_url", "https://connect.square.test", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> SquareConnector {
        Square::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "USD", "cnon:card-nonce-ok")
            .with_metadata(json!({"reference_id": "order-42"}))
    }

    fn payment_body() -> Value {
        json!({"payment": {"id": "pay_123", "status": "APPROVED"}})
    }

    #[test]
    fn manifest_advertises_payment_operations_without_payout() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "square");
        assert!(manifest.sandbox());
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

    #[test]
    fn default_base_url_is_the_public_api_root() {
        assert_eq!(DEFAULT_SQUARE_BASE_URL, "https://connect.squareup.com");
    }

    #[tokio::test]
    async fn authorize_posts_square_payment_shape() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "pay_123");
        assert_eq!(response.status, "APPROVED");

        let call = transport.last();
        assert_eq!(call.url, "https://connect.square.test/v2/payments");
        assert_eq!(call.body["source_id"], "cnon:card-nonce-ok");
        assert_eq!(call.body["amount_money"]["amount"], 1_000);
        assert_eq!(call.body["amount_money"]["currency"], "USD");
        assert_eq!(call.body["idempotency_key"], "idem-1");
        assert_eq!(call.body["reference_id"], "order-42");
        assert!(
            call.headers
                .contains(&("Authorization".to_owned(), format!("Bearer {TOKEN}")))
        );
        assert!(
            call.headers
                .contains(&("Square-Version".to_owned(), SQUARE_VERSION.to_owned()))
        );
        assert!(
            call.headers
                .contains(&("Content-Type".to_owned(), "application/json".to_owned()))
        );
    }

    #[tokio::test]
    async fn authorize_falls_back_to_the_idempotency_key_as_reference() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-9", 500, "EUR", "cnon:card-nonce-ok");

        connector.authorize(&request).await.expect("authorize");
        let call = transport.last();
        assert_eq!(call.body["reference_id"], "idem-9");
        assert_eq!(call.body["amount_money"]["currency"], "EUR");
    }

    #[tokio::test]
    async fn idempotency_key_is_stable_across_retries() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = request();

        connector.authorize(&request).await.expect("first");
        connector.authorize(&request).await.expect("second");

        let calls = transport.calls.lock().expect("calls");
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].body["idempotency_key"], "idem-1");
        assert_eq!(
            calls[0].body["idempotency_key"],
            calls[1].body["idempotency_key"]
        );
    }

    #[tokio::test]
    async fn capture_uses_the_complete_path_and_extracts_the_payment() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 0, "USD", "pay_123");

        let response = connector.capture(&request).await.expect("capture");
        assert_eq!(response.provider_reference, "pay_123");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://connect.square.test/v2/payments/pay_123/complete"
        );
    }

    #[tokio::test]
    async fn void_uses_the_cancel_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"payment": {"id": "pay_123", "status": "CANCELED"}}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "pay_123");

        let response = connector.void(&request).await.expect("void");
        assert_eq!(response.status, "CANCELED");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://connect.square.test/v2/payments/pay_123/cancel"
        );
    }

    #[tokio::test]
    async fn refund_posts_payment_id_and_extracts_the_refund() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"refund": {"id": "ref_123", "status": "PENDING"}}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "pay_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "ref_123");
        assert_eq!(response.status, "PENDING");
        let call = transport.last();
        assert_eq!(call.url, "https://connect.square.test/v2/refunds");
        assert_eq!(call.body["payment_id"], "pay_123");
        assert_eq!(call.body["amount_money"]["amount"], 250);
        assert_eq!(call.body["idempotency_key"], "idem-4");
    }

    #[tokio::test]
    async fn payout_is_unsupported() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = request();

        let error = connector.payout(&request).await.expect_err("payout");
        assert_eq!(error.code(), "unsupported_operation");
        assert!(!error.retryable());
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn maps_square_error_json() {
        let transport = Arc::new(FakeTransport::new(
            402,
            json!({"errors": [{"code": "CARD_DECLINED", "detail": "Card declined.", "category": "PAYMENT_METHOD_ERROR"}]}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("declined");
        assert_eq!(error.code(), "CARD_DECLINED");
        assert_eq!(error.message(), "Card declined.");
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
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("", 1_000, "USD", "cnon:card-nonce-ok");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_non_positive_amount() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 0, "USD", "cnon:card-nonce-ok");

        let error = connector.authorize(&request).await.expect_err("amount");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"payment": {"status": "APPROVED"}}),
        ));
        let connector = connector(transport);

        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing id");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_access_token() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);

        let rendered = format!("{connector:?}");
        assert!(!rendered.contains(TOKEN));
        assert!(rendered.contains("<redacted>"));
    }

    #[test]
    fn response_debug_does_not_contain_the_token() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let response: ConnectorResponse = ConnectorResponse::new("pay_1", "APPROVED", json!({}));

        let rendered = format!("{connector:?} {response:?}");
        assert!(!rendered.contains(TOKEN));
    }
}
