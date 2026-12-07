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
use serde_json::{Value, json};

use crate::money_amount::MoneyAmount;
use crate::providers::paypal::error_mapper::PayPalErrorMapper;

/// PayPal sandbox API root used when `PAYPAL_BASE_URL` is unset.
pub const DEFAULT_PAYPAL_BASE_URL: &str = "https://api-m.sandbox.paypal.com";

/// Currencies PayPal settles without special activation.
pub(crate) const CURRENCIES: &[&str] = &[
    "USD", "EUR", "GBP", "CAD", "AUD", "JPY", "SGD", "HKD", "MXN", "BRL", "CHF", "SEK", "NOK",
    "DKK", "NZD",
];

/// Countries with standard PayPal availability.
pub(crate) const COUNTRIES: &[&str] = &[
    "US", "GB", "DE", "FR", "NL", "IE", "ES", "IT", "CA", "AU", "NZ", "SG", "HK", "JP", "MX", "BR",
];

/// PayPal connector over the provider-neutral [`Connector`] surface.
///
/// The client secret and the pre-issued access token are never serialized or logged;
/// [`std::fmt::Debug`] redacts both. Every call carries the caller's idempotency key in the
/// `PayPal-Request-Id` header.
pub struct PayPalConnector {
    manifest: ConnectorManifest,
    base_url: String,
    client_id: String,
    access_token: String,
    transport: Arc<dyn HttpTransport>,
}

impl PayPalConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        client_id: String,
        access_token: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            client_id,
            access_token,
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
                format!("Bearer {}", self.access_token),
            ),
            ("PayPal-Request-Id".to_owned(), idempotency_key.to_owned()),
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
        if !(200..300).contains(&status) {
            return Err(PayPalErrorMapper::map(status, &response));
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
                body.pointer("/batch_header/payout_batch_id")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
            })
            .or_else(|| {
                body.pointer("/purchase_units/0/payments/captures/0/id")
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
                body.pointer("/batch_header/batch_status")
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
            })
            .map(str::to_owned)
    }

    fn reference_id(request: &ConnectorRequest) -> String {
        request
            .metadata
            .get("reference_id")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| request.idempotency_key.clone(), str::to_owned)
    }

    fn amount(request: &ConnectorRequest) -> Result<MoneyAmount, ConnectorError> {
        MoneyAmount::from_minor(&request.currency, request.amount_minor)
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
impl Connector for PayPalConnector {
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
            "intent": "CAPTURE",
            "purchase_units": [{
                "reference_id": Self::reference_id(request),
                "amount": amount.as_currency_code_value(),
            }],
        });
        self.post("/v2/checkout/orders", request, body).await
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
            "/v2/checkout/orders/{}/capture",
            request.payment_method_token
        );
        self.post(&path, request, json!({})).await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let path = format!(
            "/v2/payments/authorizations/{}/void",
            request.payment_method_token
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
            "/v2/payments/captures/{}/refund",
            request.payment_method_token
        );
        let body = if request.amount_minor > 0 {
            json!({"amount": Self::amount(request)?.as_currency_code_value()})
        } else {
            json!({})
        };
        self.post(&path, request, body).await
    }

    async fn payout(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        Self::require_positive_amount(request)?;
        let amount = Self::amount(request)?;
        let body = json!({
            "sender_batch_header": {
                "sender_batch_id": request.idempotency_key,
                "email_subject": "Payout",
            },
            "items": [{
                "recipient_type": "EMAIL",
                "receiver": request.payment_method_token,
                "sender_item_id": request.idempotency_key,
                "amount": amount.as_currency_code_value(),
            }],
        });
        self.post("/v1/payments/payouts", request, body).await
    }
}

impl std::fmt::Debug for PayPalConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PayPalConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("client_id", &self.client_id)
            .field("secret", &"<redacted>")
            .field("access_token", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// PayPal provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct PayPal;

impl PayPal {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<PayPalConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_PAYPAL_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let client_id = credentials.required("client_id")?.to_owned();
        let access_token = credentials.required("access_token")?.to_owned();
        Ok(PayPalConnector::assemble(
            manifest,
            base_url,
            client_id,
            access_token,
            transport,
        ))
    }
}

impl Provider for PayPal {
    const ID: &'static str = "paypal";
    const DISPLAY_NAME: &'static str = "PayPal";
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
        CredentialField::plain("client_id", &["PAYPAL_CLIENT_ID"]).required(),
        CredentialField::secret("secret", &["PAYPAL_SECRET"]),
        CredentialField::secret("access_token", &["PAYPAL_ACCESS_TOKEN"]),
        CredentialField::url("base_url", &["PAYPAL_BASE_URL"]).default(DEFAULT_PAYPAL_BASE_URL),
        CredentialField::flag("sandbox", &["PAYPAL_SANDBOX"]),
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

    use super::{PayPal, PayPalConnector};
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
        credentials.insert("client_id", "client-id", false);
        credentials.insert("secret", "client-secret", true);
        credentials.insert("access_token", "access-token", true);
        credentials.insert("base_url", "https://api-m.sandbox.test", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> PayPalConnector {
        PayPal::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "USD", "pm_card")
            .with_metadata(json!({"reference_id": "order-42"}))
    }

    #[test]
    fn manifest_advertises_payment_operations() {
        let connector = connector(Arc::new(FakeTransport::new(200, json!({}))));
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "paypal");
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

    #[tokio::test]
    async fn authorize_shapes_order_body_and_idempotency_header() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"id": "ORDER-1", "status": "CREATED"}),
        ));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "ORDER-1");
        assert_eq!(response.status, "CREATED");

        let call = transport.last();
        assert_eq!(call.url, "https://api-m.sandbox.test/v2/checkout/orders");
        assert_eq!(call.body["intent"], "CAPTURE");
        assert_eq!(call.body["purchase_units"][0]["reference_id"], "order-42");
        assert_eq!(
            call.body["purchase_units"][0]["amount"]["currency_code"],
            "USD"
        );
        assert_eq!(call.body["purchase_units"][0]["amount"]["value"], "10.00");
        assert!(
            call.headers
                .contains(&("PayPal-Request-Id".to_owned(), "idem-1".to_owned()))
        );
        assert!(
            call.headers
                .contains(&("Authorization".to_owned(), "Bearer access-token".to_owned()))
        );
        assert!(
            call.headers
                .contains(&("Content-Type".to_owned(), "application/json".to_owned()))
        );
    }

    #[tokio::test]
    async fn authorize_defaults_reference_id_to_the_idempotency_key() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"id": "ORDER-1", "status": "CREATED"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-9", 250, "EUR", "pm_card");

        connector.authorize(&request).await.expect("authorize");
        let call = transport.last();
        assert_eq!(call.body["purchase_units"][0]["reference_id"], "idem-9");
        assert_eq!(call.body["purchase_units"][0]["amount"]["value"], "2.50");
    }

    #[tokio::test]
    async fn capture_void_and_refund_use_provider_paths() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "CAPTURE-1", "status": "COMPLETED"}),
        ));
        let connector = connector(Arc::clone(&transport));

        connector
            .capture(&ConnectorRequest::new("idem-2", 0, "USD", "ORDER-1"))
            .await
            .expect("capture");
        assert_eq!(
            transport.last().url,
            "https://api-m.sandbox.test/v2/checkout/orders/ORDER-1/capture"
        );

        connector
            .void(&ConnectorRequest::new("idem-3", 0, "USD", "AUTH-1"))
            .await
            .expect("void");
        assert_eq!(
            transport.last().url,
            "https://api-m.sandbox.test/v2/payments/authorizations/AUTH-1/void"
        );

        connector
            .refund(&ConnectorRequest::new("idem-4", 500, "USD", "CAPTURE-1"))
            .await
            .expect("refund");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api-m.sandbox.test/v2/payments/captures/CAPTURE-1/refund"
        );
        assert_eq!(call.body["amount"]["value"], "5.00");
    }

    #[tokio::test]
    async fn void_without_a_body_falls_back_to_the_request_reference() {
        let transport = Arc::new(FakeTransport::new(204, Value::Null));
        let connector = connector(transport);

        let response = connector
            .void(&ConnectorRequest::new("idem-5", 0, "USD", "AUTH-9"))
            .await
            .expect("void");
        assert_eq!(response.provider_reference, "AUTH-9");
        assert_eq!(response.status, "unknown");
    }

    #[tokio::test]
    async fn payout_posts_a_batch_and_reads_the_batch_id() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"batch_header": {"payout_batch_id": "BATCH-1", "batch_status": "PENDING"}}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-6", 900, "EUR", "merchant@example.com");

        let response = connector.payout(&request).await.expect("payout");
        assert_eq!(response.provider_reference, "BATCH-1");
        assert_eq!(response.status, "PENDING");
        let call = transport.last();
        assert_eq!(call.url, "https://api-m.sandbox.test/v1/payments/payouts");
        assert_eq!(
            call.body["sender_batch_header"]["sender_batch_id"],
            "idem-6"
        );
        assert_eq!(call.body["items"][0]["amount"]["value"], "9.00");
    }

    #[tokio::test]
    async fn maps_paypal_error_bodies() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({
                "name": "UNPROCESSABLE_ENTITY",
                "message": "The requested action could not be performed.",
                "details": [{"issue": "AMOUNT_MISMATCH"}]
            }),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("declined");
        assert_eq!(error.code(), "UNPROCESSABLE_ENTITY");
        assert_eq!(
            error.message(),
            "The requested action could not be performed."
        );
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
            .authorize(&ConnectorRequest::new("", 1_000, "USD", "pm_card"))
            .await
            .expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[test]
    fn debug_redacts_secrets() {
        let connector = connector(Arc::new(FakeTransport::new(200, json!({}))));
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("client-secret"));
        assert!(!rendered.contains("access-token"));
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("client-id"));
    }
}
