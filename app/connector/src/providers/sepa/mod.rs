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
use serde_json::{Map, Value, json};

use crate::providers::sepa::error::SepaError;

/// SEPA gateway root used when `SEPA_BASE_URL` is unset.
pub const DEFAULT_SEPA_BASE_URL: &str = "https://bank-gateway.local/sepa";

/// Currency used when the request does not name one.
pub const DEFAULT_SEPA_CURRENCY: &str = "EUR";

/// Currencies the connector advertises.
pub(crate) const CURRENCIES: &[&str] = &["EUR"];

/// Countries the connector advertises.
pub(crate) const COUNTRIES: &[&str] = &[
    "AT", "BE", "DE", "ES", "FI", "FR", "GR", "IE", "IT", "LU", "NL", "PT",
];

/// SEPA connector over the provider-neutral [`Connector`] surface.
///
/// The API key is never serialized or logged; [`std::fmt::Debug`] redacts it. Bodies are JSON
/// and every call carries the caller's `Idempotency-Key` plus a bearer token.
pub struct SepaConnector {
    manifest: ConnectorManifest,
    base_url: String,
    api_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl SepaConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Currency used when a request does not specify one.
    #[must_use]
    pub fn default_currency(&self) -> &str {
        DEFAULT_SEPA_CURRENCY
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        api_key: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            api_key,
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
                format!("Bearer {}", self.api_key),
            ),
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
            return Err(SepaError::from_response(status, &body));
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

    fn request_currency(&self, request: &ConnectorRequest) -> String {
        let currency = request.currency.trim();
        if currency.is_empty() {
            self.default_currency().to_owned()
        } else {
            currency.to_ascii_uppercase()
        }
    }

    fn validate(&self, request: &ConnectorRequest) -> Result<(), ConnectorError> {
        let mut normalized = request.clone();
        if normalized.currency.trim().is_empty() {
            normalized.currency = self.default_currency().to_owned();
        }
        normalized.validate()
    }

    fn require_amount(&self, request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }

    fn details(&self, request: &ConnectorRequest) -> Map<String, Value> {
        let mut body = Map::new();
        body.insert("amount_minor".to_owned(), json!(request.amount_minor));
        body.insert("currency".to_owned(), json!(self.request_currency(request)));
        body.insert("idempotency_key".to_owned(), json!(request.idempotency_key));
        body.insert("metadata".to_owned(), request.metadata.clone());
        body
    }

    fn bank_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = self.details(request);
        body.insert("iban_token".to_owned(), json!(request.payment_method_token));
        Value::Object(body)
    }

    fn payment_path(reference: &str, action: &str) -> String {
        format!("/v1/payments/{reference}/{action}")
    }
}

#[async_trait]
impl Connector for SepaConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        self.validate(request)?;
        self.require_amount(request)?;
        let body = self.bank_body(request);
        self.post("/v1/payments", request, body).await
    }

    async fn capture(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        self.validate(request)?;
        if request.amount_minor < 0 {
            return Err(ConnectorError::invalid_request(
                "capture amount must not be negative",
            ));
        }
        let body = Value::Object(self.details(request));
        self.post(
            &Self::payment_path(&request.payment_method_token, "capture"),
            request,
            body,
        )
        .await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        self.validate(request)?;
        let mut body = Map::new();
        body.insert("idempotency_key".to_owned(), json!(request.idempotency_key));
        body.insert("metadata".to_owned(), request.metadata.clone());
        self.post(
            &Self::payment_path(&request.payment_method_token, "cancel"),
            request,
            Value::Object(body),
        )
        .await
    }

    async fn refund(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        self.validate(request)?;
        if request.amount_minor < 0 {
            return Err(ConnectorError::invalid_request(
                "refund amount must not be negative",
            ));
        }
        let body = Value::Object(self.details(request));
        self.post(
            &Self::payment_path(&request.payment_method_token, "refunds"),
            request,
            body,
        )
        .await
    }

    async fn payout(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        self.validate(request)?;
        self.require_amount(request)?;
        let body = self.bank_body(request);
        self.post("/v1/payouts", request, body).await
    }
}

impl std::fmt::Debug for SepaConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SepaConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("api_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// SEPA provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Sepa;

impl Sepa {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<SepaConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_SEPA_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let api_key = credentials.required("api_key")?.to_owned();
        Ok(SepaConnector::assemble(
            manifest, base_url, api_key, transport,
        ))
    }
}

impl Provider for Sepa {
    const ID: &'static str = "sepa";
    const DISPLAY_NAME: &'static str = "SEPA";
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
        CredentialField::secret("api_key", &["SEPA_API_KEY"]),
        CredentialField::url("base_url", &["SEPA_BASE_URL"]).default(DEFAULT_SEPA_BASE_URL),
        CredentialField::flag("sandbox", &["SEPA_SANDBOX"]),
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

    use super::{DEFAULT_SEPA_BASE_URL, DEFAULT_SEPA_CURRENCY, Sepa, SepaConnector};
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

    const API_KEY: &str = "sepa-secret-key";

    fn credentials() -> Credentials {
        let mut credentials = Credentials::new();
        credentials.insert("api_key", API_KEY, true);
        credentials.insert("base_url", "https://bank-gateway.test/sepa", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> SepaConnector {
        Sepa::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "EUR", "iban_123")
            .with_metadata(json!({"order": "42", "attempt": 2}))
    }

    fn payment_body() -> Value {
        json!({"id": "pay_123", "status": "requires_capture"})
    }

    #[test]
    fn manifest_advertises_payment_and_payout_operations() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "sepa");
        assert_eq!(manifest.display_name(), "SEPA");
        assert!(manifest.sandbox());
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

    #[test]
    fn defaults_are_stable() {
        assert_eq!(DEFAULT_SEPA_BASE_URL, "https://bank-gateway.local/sepa");
        assert_eq!(DEFAULT_SEPA_CURRENCY, "EUR");
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        assert_eq!(connector.default_currency(), "EUR");
    }

    #[tokio::test]
    async fn authorize_posts_the_payment_shape() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "pay_123");
        assert_eq!(response.status, "requires_capture");

        let call = transport.last();
        assert_eq!(call.url, "https://bank-gateway.test/sepa/v1/payments");
        assert_eq!(call.body["amount_minor"], 1_000);
        assert_eq!(call.body["currency"], "EUR");
        assert_eq!(call.body["iban_token"], "iban_123");
        assert_eq!(call.body["idempotency_key"], "idem-1");
        assert_eq!(call.body["metadata"]["order"], "42");
        assert_eq!(call.body["metadata"]["attempt"], 2);
    }

    #[tokio::test]
    async fn sends_bearer_and_idempotency_headers() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));

        connector.authorize(&request()).await.expect("authorize");
        let headers = transport.last().headers;

        assert!(headers.contains(&("Authorization".to_owned(), format!("Bearer {API_KEY}"))));
        assert!(headers.contains(&("Idempotency-Key".to_owned(), "idem-1".to_owned())));
        assert!(headers.contains(&("Content-Type".to_owned(), "application/json".to_owned())));
    }

    #[tokio::test]
    async fn missing_currency_defaults_to_eur() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "", "iban_123");

        connector.authorize(&request).await.expect("authorize");
        assert_eq!(transport.last().body["currency"], "EUR");
    }

    #[tokio::test]
    async fn capture_uses_the_capture_path() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 500, "EUR", "pay_123");

        let response = connector.capture(&request).await.expect("capture");
        assert_eq!(response.provider_reference, "pay_123");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://bank-gateway.test/sepa/v1/payments/pay_123/capture"
        );
        assert_eq!(call.body["amount_minor"], 500);
    }

    #[tokio::test]
    async fn void_uses_the_cancel_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "pay_123", "status": "canceled"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 0, "EUR", "pay_123");

        let response = connector.void(&request).await.expect("void");
        assert_eq!(response.status, "canceled");
        assert_eq!(
            transport.last().url,
            "https://bank-gateway.test/sepa/v1/payments/pay_123/cancel"
        );
    }

    #[tokio::test]
    async fn refund_posts_to_the_refunds_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "ref_123", "status": "pending"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 250, "EUR", "pay_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "ref_123");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://bank-gateway.test/sepa/v1/payments/pay_123/refunds"
        );
        assert_eq!(call.body["amount_minor"], 250);
    }

    #[tokio::test]
    async fn payout_posts_to_the_payouts_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "po_123", "status": "queued"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-6", 900, "EUR", "iban_456");

        let response = connector.payout(&request).await.expect("payout");
        assert_eq!(response.status, "queued");
        let call = transport.last();
        assert_eq!(call.url, "https://bank-gateway.test/sepa/v1/payouts");
        assert_eq!(call.body["iban_token"], "iban_456");
    }

    #[tokio::test]
    async fn maps_gateway_error_json() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({"code": "account_closed", "message": "Bank account is closed."}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("declined");
        assert_eq!(error.code(), "account_closed");
        assert_eq!(error.message(), "Bank account is closed.");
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
        let request = ConnectorRequest::new("", 1_000, "EUR", "iban_123");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_non_positive_amount() {
        let transport = Arc::new(FakeTransport::new(200, payment_body()));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-7", 0, "EUR", "iban_123");

        let error = connector.authorize(&request).await.expect_err("amount");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"status": "requires_capture"}),
        ));
        let connector = connector(transport);

        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing id");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);

        let rendered = format!("{connector:?}");
        assert!(!rendered.contains(API_KEY));
        assert!(rendered.contains("<redacted>"));
    }

    #[test]
    fn response_debug_does_not_contain_the_api_key() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let response: ConnectorResponse =
            ConnectorResponse::new("pay_1", "requires_capture", json!({}));

        let rendered = format!("{connector:?} {response:?}");
        assert!(!rendered.contains(API_KEY));
    }
}
