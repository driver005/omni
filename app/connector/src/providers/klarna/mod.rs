use crate::core::Capability;
use crate::credential_field::CredentialField;
mod error_mapper;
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
use serde_json::{Value, json};

use crate::providers::klarna::error_mapper::KlarnaErrorMapper;

/// Klarna playground API root used when `KLARNA_BASE_URL` is unset.
pub const DEFAULT_KLARNA_BASE_URL: &str = "https://api.playground.klarna.com";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["EUR", "GBP", "USD", "SEK", "NOK", "DKK", "PLN"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["GB", "DE", "FR", "NL", "SE", "NO", "DK", "US", "AU"];

/// Country sent when the request metadata does not override it.
const DEFAULT_PURCHASE_COUNTRY: &str = "US";

/// Klarna connector over the provider-neutral [`Connector`] surface.
///
/// The password is not retained after construction; only the derived Basic authorization value
/// is stored, and [`std::fmt::Debug`] redacts it. Klarna amounts are already expressed in minor
/// units, so `order_amount`, `unit_price`, and `total_amount` pass through unchanged.
pub struct KlarnaConnector {
    manifest: ConnectorManifest,
    base_url: String,
    username: String,
    authorization: String,
    transport: Arc<dyn HttpTransport>,
}

impl KlarnaConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// API username used for the Basic authorization header.
    #[must_use]
    pub fn username(&self) -> &str {
        &self.username
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        username: String,
        authorization: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            username,
            authorization,
            transport,
        }
    }

    /// Encodes `username:password` for the Basic authorization header.
    pub(crate) fn basic_authorization(username: &str, password: &str) -> String {
        base64::engine::general_purpose::STANDARD.encode(format!("{username}:{password}"))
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
            (
                "Klarna-Idempotency-Key".to_owned(),
                idempotency_key.to_owned(),
            ),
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
        self.response(status, response, request)
    }

    fn response(
        &self,
        status: u16,
        body: Value,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        if !(200..300).contains(&status) {
            return Err(KlarnaErrorMapper::map(status, &body));
        }
        Ok(ConnectorResponse::new(
            Self::reference_of(&body).unwrap_or_else(|| request.payment_method_token.clone()),
            Self::status_of(&body).unwrap_or_else(|| "unknown".to_owned()),
            body,
        ))
    }

    fn reference_of(body: &Value) -> Option<String> {
        body.get("order_id")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                body.get("capture_id")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
            })
            .or_else(|| {
                body.get("refund_id")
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
                body.get("order_status")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
            })
            .or_else(|| {
                body.get("fraud_status")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
            })
            .map(str::to_owned)
    }

    fn require_positive_amount(request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }

    fn purchase_country(request: &ConnectorRequest) -> String {
        request
            .metadata
            .get("purchase_country")
            .or_else(|| request.metadata.get("country"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| value.len() == 2 && value.chars().all(|c| c.is_ascii_alphabetic()))
            .map_or_else(
                || DEFAULT_PURCHASE_COUNTRY.to_owned(),
                str::to_ascii_uppercase,
            )
    }

    fn order_line_name(request: &ConnectorRequest) -> String {
        request
            .metadata
            .get("description")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| "Omni order".to_owned(), str::to_owned)
    }

    fn order_path(reference: &str, action: Option<&str>) -> String {
        action.map_or_else(
            || format!("/ordermanagement/v1/orders/{reference}"),
            |action| format!("/ordermanagement/v1/orders/{reference}/{action}"),
        )
    }
}

#[async_trait]
impl Connector for KlarnaConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        Self::require_positive_amount(request)?;
        let body = json!({
            "purchase_country": Self::purchase_country(request),
            "purchase_currency": request.currency,
            "order_amount": request.amount_minor,
            "order_lines": [{
                "name": Self::order_line_name(request),
                "quantity": 1,
                "unit_price": request.amount_minor,
                "total_amount": request.amount_minor,
            }],
            "merchant_reference1": request.idempotency_key,
        });
        self.post("/checkout/v3/orders", request, body).await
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
        let path = Self::order_path(&request.payment_method_token, Some("captures"));
        self.post(&path, request, json!({})).await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let path = Self::order_path(&request.payment_method_token, Some("cancel"));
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
        let path = Self::order_path(&request.payment_method_token, Some("refunds"));
        self.post(&path, request, json!({})).await
    }
}

impl std::fmt::Debug for KlarnaConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("KlarnaConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("username", &self.username)
            .field("authorization", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Klarna provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Klarna;

impl Klarna {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<KlarnaConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_KLARNA_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let username = credentials.required("username")?.to_owned();
        let password = credentials.required("password")?;
        let authorization = KlarnaConnector::basic_authorization(&username, password);
        Ok(KlarnaConnector::assemble(
            manifest,
            base_url,
            username,
            authorization,
            transport,
        ))
    }
}

impl Provider for Klarna {
    const ID: &'static str = "klarna";
    const DISPLAY_NAME: &'static str = "Klarna";
    const OPERATIONS: &'static [Operation] = &[
        Operation::Authorize,
        Operation::Capture,
        Operation::Void,
        Operation::Refund,
    ];
    const CURRENCIES: &'static [&'static str] = CURRENCIES;
    const COUNTRIES: &'static [&'static str] = COUNTRIES;
    const CREDENTIALS: &'static [CredentialField] = &[
        CredentialField::plain("username", &["KLARNA_USERNAME"]).required(),
        CredentialField::secret("password", &["KLARNA_PASSWORD"]),
        CredentialField::url("base_url", &["KLARNA_BASE_URL"]).default(DEFAULT_KLARNA_BASE_URL),
    ];

    const EXTRA_CAPABILITIES: &'static [Capability] = &[Capability::Dispute];

    fn sandbox(credentials: &Credentials) -> bool {
        let base = credentials.text("base_url");
        base.contains("playground") || base.contains("sandbox")
    }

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
    use serde_json::{Value, json};

    use super::{Klarna, KlarnaConnector};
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
            Ok(self.response.lock().expect("response").clone())
        }
    }

    fn credentials() -> Credentials {
        let mut credentials = Credentials::new();
        credentials.insert("username", "klarna_user", false);
        credentials.insert("password", "klarna_password", true);
        credentials.insert("base_url", "https://api.playground.test", false);
        credentials
    }

    fn test_connector(transport: Arc<FakeTransport>) -> KlarnaConnector {
        Klarna::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_234, "EUR", "klarna_order")
            .with_metadata(json!({"description": "Order 42", "purchase_country": "de"}))
    }

    fn success() -> (u16, Value) {
        (
            201,
            json!({"order_id": "order_123", "status": "checkout_complete"}),
        )
    }

    fn header(call: &Call, name: &str) -> Option<String> {
        call.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }

    fn expected_authorization() -> String {
        base64::engine::general_purpose::STANDARD.encode("klarna_user:klarna_password")
    }

    #[test]
    fn manifest_advertises_payment_operations_and_dispute() {
        let connector = test_connector(Arc::new(FakeTransport::new(200, json!({}))));
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "klarna");
        assert_eq!(manifest.display_name(), "Klarna");
        assert!(manifest.sandbox());
        for capability in [
            Capability::Authorize,
            Capability::Capture,
            Capability::Void,
            Capability::Refund,
            Capability::Dispute,
        ] {
            assert!(manifest.supports(capability), "missing {capability}");
        }
        assert!(!manifest.supports(Capability::Payout));
    }

    #[tokio::test]
    async fn authorize_shapes_the_order_body_and_auth_headers() {
        let transport = Arc::new(FakeTransport::new(success().0, success().1));
        let connector = test_connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "order_123");
        assert_eq!(response.status, "checkout_complete");

        let call = transport.last();
        assert_eq!(call.url, "https://api.playground.test/checkout/v3/orders");
        assert_eq!(call.body["purchase_country"], "DE");
        assert_eq!(call.body["purchase_currency"], "EUR");
        assert_eq!(call.body["order_amount"], 1_234);
        assert_eq!(call.body["order_lines"][0]["name"], "Order 42");
        assert_eq!(call.body["order_lines"][0]["quantity"], 1);
        assert_eq!(call.body["order_lines"][0]["unit_price"], 1_234);
        assert_eq!(call.body["order_lines"][0]["total_amount"], 1_234);
        assert_eq!(call.body["merchant_reference1"], "idem-1");
        assert_eq!(
            header(&call, "Authorization"),
            Some(format!("Basic {}", expected_authorization()))
        );
        assert_eq!(
            header(&call, "Klarna-Idempotency-Key"),
            Some("idem-1".to_owned())
        );
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
    }

    #[tokio::test]
    async fn authorize_defaults_country_and_order_line_name() {
        let transport = Arc::new(FakeTransport::new(success().0, success().1));
        let connector = test_connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "GBP", "klarna_order");

        connector.authorize(&request).await.expect("authorize");
        let call = transport.last();
        assert_eq!(call.body["purchase_country"], "US");
        assert_eq!(call.body["order_lines"][0]["name"], "Omni order");
        assert_eq!(call.body["order_amount"], 500);
    }

    #[tokio::test]
    async fn capture_void_and_refund_use_ordermanagement_paths() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"order_id": "order_123", "capture_id": "capture_1"}),
        ));
        let connector = test_connector(Arc::clone(&transport));

        connector
            .capture(&ConnectorRequest::new("idem-3", 0, "EUR", "order_123"))
            .await
            .expect("capture");
        assert_eq!(
            transport.last().url,
            "https://api.playground.test/ordermanagement/v1/orders/order_123/captures"
        );

        connector
            .void(&ConnectorRequest::new("idem-4", 0, "EUR", "order_123"))
            .await
            .expect("void");
        assert_eq!(
            transport.last().url,
            "https://api.playground.test/ordermanagement/v1/orders/order_123/cancel"
        );

        connector
            .refund(&ConnectorRequest::new("idem-5", 250, "EUR", "order_123"))
            .await
            .expect("refund");
        assert_eq!(
            transport.last().url,
            "https://api.playground.test/ordermanagement/v1/orders/order_123/refunds"
        );
    }

    #[tokio::test]
    async fn reference_falls_back_to_capture_id_then_request_reference() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"capture_id": "capture_1", "status": "captured"}),
        ));
        let connector = test_connector(Arc::clone(&transport));

        let response = connector
            .capture(&ConnectorRequest::new("idem-6", 0, "EUR", "order_123"))
            .await
            .expect("capture");
        assert_eq!(response.provider_reference, "capture_1");

        let transport = Arc::new(FakeTransport::new(204, Value::Null));
        let connector = test_connector(transport);
        let response = connector
            .void(&ConnectorRequest::new("idem-7", 0, "EUR", "order_123"))
            .await
            .expect("void");
        assert_eq!(response.provider_reference, "order_123");
        assert_eq!(response.status, "unknown");
    }

    #[tokio::test]
    async fn maps_klarna_error_json() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({
                "error_code": "BAD_VALUE",
                "error_messages": ["order_amount must be positive"],
            }),
        ));
        let connector = test_connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "BAD_VALUE");
        assert_eq!(error.message(), "order_amount must be positive");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn classifies_retryable_provider_statuses() {
        for status in [429, 500, 503] {
            let transport = Arc::new(FakeTransport::new(status, json!({})));
            let connector = test_connector(transport);
            let error = connector.authorize(&request()).await.expect_err("status");
            assert!(error.retryable(), "status {status} should be retryable");
        }
        let transport = Arc::new(FakeTransport::new(400, json!({})));
        let connector = test_connector(transport);
        let error = connector.authorize(&request()).await.expect_err("status");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn rejects_invalid_request_before_calling_provider() {
        let transport = Arc::new(FakeTransport::new(success().0, success().1));
        let connector = test_connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("", 1_000, "EUR", "klarna_order");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[test]
    fn debug_redacts_the_authorization_value() {
        let connector = test_connector(Arc::new(FakeTransport::new(200, json!({}))));
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("klarna_password"));
        assert!(!rendered.contains(&expected_authorization()));
        assert!(rendered.contains("klarna_user"));
        assert!(rendered.contains("<redacted>"));
    }
}
