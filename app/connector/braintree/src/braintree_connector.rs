use std::sync::Arc;

use async_trait::async_trait;
use connector::{
    Connector, ConnectorError, ConnectorManifest, ConnectorRequest, ConnectorResponse,
    HttpTransport,
};
use serde_json::{Value, json};

use crate::braintree_amount::BraintreeAmount;
use crate::braintree_connector_builder::BraintreeConnectorBuilder;
use crate::braintree_error_mapper::BraintreeErrorMapper;

/// Base URL used when `BRAINTREE_BASE_URL` is unset.
pub const DEFAULT_BRAINTREE_BASE_URL: &str = "https://api.braintreegateway.com";

/// Currencies Braintree settles without special activation.
pub(crate) const CURRENCIES: &[&str] = &[
    "USD", "EUR", "GBP", "CAD", "AUD", "CHF", "SEK", "NOK", "DKK", "JPY", "SGD", "HKD", "NZD",
];

/// Countries with standard Braintree availability.
pub(crate) const COUNTRIES: &[&str] = &[
    "US", "GB", "DE", "FR", "NL", "IE", "ES", "IT", "CA", "AU", "NZ", "SG", "HK", "JP",
];

/// The shared transport only posts, so `PUT` routes advertise the verb in a header that a
/// transport adapter or deterministic gateway can honor.
const METHOD_OVERRIDE_HEADER: &str = "X-HTTP-Method-Override";

/// Braintree connector over the provider-neutral [`Connector`] surface.
///
/// The private key and the derived basic authorization value are never serialized or logged;
/// [`std::fmt::Debug`] redacts both. Every call carries the caller's idempotency key.
pub struct BraintreeConnector {
    manifest: ConnectorManifest,
    base_url: String,
    public_key: String,
    merchant_id: String,
    authorization: String,
    transport: Arc<dyn HttpTransport>,
}

impl BraintreeConnector {
    /// Starts a builder with the required API credentials.
    #[must_use]
    pub fn builder(
        public_key: impl Into<String>,
        private_key: impl Into<String>,
        merchant_id: impl Into<String>,
    ) -> BraintreeConnectorBuilder {
        BraintreeConnectorBuilder::new(public_key, private_key, merchant_id)
    }

    /// Builds a connector from `BRAINTREE_PUBLIC_KEY`, `BRAINTREE_PRIVATE_KEY`,
    /// `BRAINTREE_MERCHANT_ID`, and an optional `BRAINTREE_BASE_URL`.
    pub fn from_env() -> Result<Self, ConnectorError> {
        let public_key = std::env::var("BRAINTREE_PUBLIC_KEY").map_err(|_| {
            ConnectorError::new(
                "missing_public_key",
                "BRAINTREE_PUBLIC_KEY is required",
                false,
            )
        })?;
        let private_key = std::env::var("BRAINTREE_PRIVATE_KEY").map_err(|_| {
            ConnectorError::new(
                "missing_private_key",
                "BRAINTREE_PRIVATE_KEY is required",
                false,
            )
        })?;
        let merchant_id = std::env::var("BRAINTREE_MERCHANT_ID").map_err(|_| {
            ConnectorError::new(
                "missing_merchant_id",
                "BRAINTREE_MERCHANT_ID is required",
                false,
            )
        })?;
        let base_url = std::env::var("BRAINTREE_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_BRAINTREE_BASE_URL.to_owned());
        Self::builder(public_key, private_key, merchant_id)
            .base_url(base_url)
            .build()
    }

    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Merchant id sent with authorization requests.
    #[must_use]
    pub fn merchant_id(&self) -> &str {
        &self.merchant_id
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        public_key: String,
        merchant_id: String,
        authorization: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            public_key,
            merchant_id,
            authorization,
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
                format!("Basic {}", self.authorization),
            ),
            ("Idempotency-Key".to_owned(), idempotency_key.to_owned()),
            ("Content-Type".to_owned(), "application/json".to_owned()),
        ]
    }

    async fn post(
        &self,
        path: &str,
        method_override: Option<&str>,
        request: &ConnectorRequest,
        body: Value,
    ) -> Result<ConnectorResponse, ConnectorError> {
        let mut headers = self.headers(&request.idempotency_key);
        if let Some(method) = method_override {
            headers.push((METHOD_OVERRIDE_HEADER.to_owned(), method.to_owned()));
        }
        let (status, response) = self
            .transport
            .post_json(&self.endpoint(path), &headers, body)
            .await?;
        if !(200..300).contains(&status) {
            return Err(BraintreeErrorMapper::map(status, &response));
        }
        Ok(ConnectorResponse::new(
            Self::reference_of(&response).unwrap_or_else(|| request.payment_method_token.clone()),
            Self::status_of(&response).unwrap_or_else(|| "unknown".to_owned()),
            response,
        ))
    }

    fn reference_of(body: &Value) -> Option<String> {
        body.get("id")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                body.pointer("/transaction/id")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
            })
            .map(str::to_owned)
    }

    fn status_of(body: &Value) -> Option<String> {
        body.get("status")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                body.pointer("/transaction/status")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
            })
            .map(str::to_owned)
    }

    fn amount(request: &ConnectorRequest) -> Result<BraintreeAmount, ConnectorError> {
        BraintreeAmount::from_minor(&request.currency, request.amount_minor)
    }

    fn require_positive_amount(request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl Connector for BraintreeConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        Self::require_positive_amount(request)?;
        let amount = Self::amount(request)?;
        let body = json!({
            "amount": amount.to_json(),
            "currency": amount.currency(),
            "payment_method_token": request.payment_method_token,
            "merchant_id": self.merchant_id,
            "idempotency_key": request.idempotency_key,
        });
        self.post("/transactions", None, request, body).await
    }

    async fn capture(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let path = format!(
            "/transactions/{}/submit_for_settlement",
            request.payment_method_token
        );
        self.post(&path, Some("PUT"), request, json!({})).await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let path = format!("/transactions/{}/void", request.payment_method_token);
        self.post(&path, Some("PUT"), request, json!({})).await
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
        let path = format!("/transactions/{}/refund", request.payment_method_token);
        let body = if request.amount_minor > 0 {
            json!({"amount": Self::amount(request)?.to_json()})
        } else {
            json!({})
        };
        self.post(&path, None, request, body).await
    }

    async fn payout(
        &self,
        _request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        Err(ConnectorError::unsupported("payout"))
    }
}

impl std::fmt::Debug for BraintreeConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BraintreeConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("public_key", &self.public_key)
            .field("private_key", &"<redacted>")
            .field("merchant_id", &self.merchant_id)
            .field("authorization", &"<redacted>")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use base64::Engine;
    use connector::{Capability, Connector, ConnectorError, ConnectorRequest, HttpTransport};
    use serde_json::{Value, json};

    use super::{BraintreeConnector, METHOD_OVERRIDE_HEADER};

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
            Ok(self.response.lock().expect("response").clone())
        }
    }

    fn connector(transport: Arc<FakeTransport>) -> BraintreeConnector {
        BraintreeConnector::builder("public-key", "private-key", "merchant-1")
            .base_url("https://api.braintree.test/")
            .sandbox(true)
            .transport(transport)
            .build()
            .expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "USD", "payment-method-1")
    }

    fn expected_authorization() -> String {
        base64::engine::general_purpose::STANDARD.encode("public-key:private-key")
    }

    #[test]
    fn manifest_advertises_supported_operations() {
        let connector = connector(Arc::new(FakeTransport::new(200, json!({}))));
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "braintree");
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

    #[tokio::test]
    async fn authorize_shapes_transaction_body_and_headers() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"id": "txn-1", "status": "authorized"}),
        ));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "txn-1");
        assert_eq!(response.status, "authorized");

        let call = transport.last();
        assert_eq!(call.url, "https://api.braintree.test/transactions");
        assert_eq!(call.body["amount"], "10.00");
        assert_eq!(call.body["currency"], "USD");
        assert_eq!(call.body["payment_method_token"], "payment-method-1");
        assert_eq!(call.body["merchant_id"], "merchant-1");
        assert_eq!(call.body["idempotency_key"], "idem-1");
        assert!(call.headers.contains(&(
            "Authorization".to_owned(),
            format!("Basic {}", expected_authorization())
        )));
        assert!(
            call.headers
                .contains(&("Idempotency-Key".to_owned(), "idem-1".to_owned()))
        );
        assert!(
            call.headers
                .contains(&("Content-Type".to_owned(), "application/json".to_owned()))
        );
    }

    #[tokio::test]
    async fn capture_and_void_target_transaction_paths() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "txn-1", "status": "submitted_for_settlement"}),
        ));
        let connector = connector(Arc::clone(&transport));

        connector
            .capture(&ConnectorRequest::new("idem-2", 0, "USD", "txn-1"))
            .await
            .expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.braintree.test/transactions/txn-1/submit_for_settlement"
        );
        assert!(
            call.headers
                .contains(&(METHOD_OVERRIDE_HEADER.to_owned(), "PUT".to_owned()))
        );

        connector
            .void(&ConnectorRequest::new("idem-3", 0, "USD", "txn-1"))
            .await
            .expect("void");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.braintree.test/transactions/txn-1/void"
        );
        assert!(
            call.headers
                .contains(&(METHOD_OVERRIDE_HEADER.to_owned(), "PUT".to_owned()))
        );
    }

    #[tokio::test]
    async fn refund_posts_an_optional_amount() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"id": "refund-1", "status": "submitted_for_settlement"}),
        ));
        let connector = connector(Arc::clone(&transport));

        let response = connector
            .refund(&ConnectorRequest::new("idem-4", 500, "USD", "txn-1"))
            .await
            .expect("refund");
        assert_eq!(response.provider_reference, "refund-1");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.braintree.test/transactions/txn-1/refund"
        );
        assert_eq!(call.body["amount"], "5.00");
    }

    #[tokio::test]
    async fn payout_is_unsupported_without_calling_the_provider() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(Arc::clone(&transport));

        let error = connector
            .payout(&ConnectorRequest::new("idem-5", 500, "USD", "txn-1"))
            .await
            .expect_err("unsupported");
        assert_eq!(error.code(), "unsupported_operation");
        assert!(!error.retryable());
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn maps_braintree_error_bodies() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({"code": "2001", "message": "Transaction declined"}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("declined");
        assert_eq!(error.code(), "2001");
        assert_eq!(error.message(), "Transaction declined");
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
        let error = connector(transport)
            .authorize(&request())
            .await
            .expect_err("status");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn rejects_invalid_request_before_calling_provider() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(Arc::clone(&transport));

        let error = connector
            .authorize(&ConnectorRequest::new("", 1_000, "USD", "pm_1"))
            .await
            .expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[test]
    fn debug_redacts_the_private_key() {
        let connector = connector(Arc::new(FakeTransport::new(200, json!({}))));
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("private-key"));
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("public-key"));
    }
}
