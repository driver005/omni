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

/// Worldpay API root used when `WORLDPAY_BASE_URL` is unset.
pub const DEFAULT_WORLDPAY_BASE_URL: &str = "https://try.access.worldpay.com";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["USD", "EUR", "GBP"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["US", "GB", "DE", "FR", "NL"];

/// Worldpay connector over the provider-neutral [`Connector`] surface.
///
/// The bearer token is never serialized or logged; [`std::fmt::Debug`] redacts it. Every call
/// carries the caller's idempotency key as the Worldpay `reference` and as the
/// `Idempotency-Key` header.
pub struct WorldpayConnector {
    manifest: ConnectorManifest,
    base_url: String,
    token: String,
    merchant_id: String,
    transport: Arc<dyn HttpTransport>,
}

impl WorldpayConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Merchant entity sent with each request.
    #[must_use]
    pub fn merchant_id(&self) -> &str {
        &self.merchant_id
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        token: String,
        merchant_id: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            token,
            merchant_id,
            transport,
        }
    }

    /// Builds the absolute provider endpoint for `path`.
    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// Builds the authentication and idempotency headers for one request.
    fn headers(&self, idempotency_key: &str) -> Vec<(String, String)> {
        vec![
            ("Authorization".to_owned(), format!("Bearer {}", self.token)),
            ("Idempotency-Key".to_owned(), idempotency_key.to_owned()),
            ("Content-Type".to_owned(), "application/json".to_owned()),
        ]
    }

    /// Posts a provider body and normalizes the response.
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

    /// Converts a provider status and body into a success or a normalized error.
    fn response(&self, status: u16, body: Value) -> Result<ConnectorResponse, ConnectorError> {
        if !(200..300).contains(&status) {
            return Err(Self::provider_error(status, &body));
        }
        let reference = body
            .get("paymentId")
            .and_then(Value::as_str)
            .or_else(|| body.get("id").and_then(Value::as_str))
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "invalid_provider_response",
                    "provider response is missing a payment identifier",
                    false,
                )
            })?;
        let provider_status = body
            .get("status")
            .or_else(|| body.get("outcome"))
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        Ok(ConnectorResponse::new(
            reference.to_owned(),
            provider_status.to_owned(),
            body,
        ))
    }

    /// Maps a Worldpay error body onto a stable connector error.
    fn provider_error(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let code = body
            .get("errorName")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| format!("http_{status}"), str::to_owned);
        let message = body
            .get("message")
            .and_then(Value::as_str)
            .map_or_else(|| format!("provider returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }

    /// Builds the amount object in provider minor units.
    fn amount(request: &ConnectorRequest) -> Value {
        json!({
            "value": request.amount_minor,
            "currency": request.currency,
        })
    }

    /// Builds the tokenized card payment method.
    fn payment_method(request: &ConnectorRequest) -> Value {
        json!({
            "type": "card",
            "token": request.payment_method_token,
        })
    }

    /// Builds the merchant entity object.
    fn merchant(&self) -> Value {
        json!({ "entity": self.merchant_id })
    }

    /// Builds a body carrying the amount, payment method, reference, and merchant.
    fn payment_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        body.insert("amount".to_owned(), Self::amount(request));
        body.insert("paymentMethod".to_owned(), Self::payment_method(request));
        body.insert(
            "reference".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        body.insert("merchant".to_owned(), self.merchant());
        Value::Object(body)
    }

    /// Builds a body carrying the amount, reference, and merchant.
    fn amount_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        body.insert("amount".to_owned(), Self::amount(request));
        body.insert(
            "reference".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        body.insert("merchant".to_owned(), self.merchant());
        Value::Object(body)
    }

    /// Builds a body carrying only the reference and merchant.
    fn reference_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        body.insert(
            "reference".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        body.insert("merchant".to_owned(), self.merchant());
        Value::Object(body)
    }

    /// Rejects non-positive amounts before calling the provider.
    fn require_amount(request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }

    /// Builds the payment-scoped path for a follow-up operation.
    fn payment_path(reference: &str, action: &str) -> String {
        format!("/payments/{reference}/{action}")
    }
}

#[async_trait]
impl Connector for WorldpayConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        Self::require_amount(request)?;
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
            &Self::payment_path(&request.payment_method_token, "cancel"),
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
        Self::require_amount(request)?;
        self.post("/payouts", request, self.payment_body(request))
            .await
    }
}

impl std::fmt::Debug for WorldpayConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorldpayConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("merchant_id", &self.merchant_id)
            .field("token", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Worldpay provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Worldpay;

impl Worldpay {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<WorldpayConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_WORLDPAY_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let token = credentials.required("token")?.to_owned();
        let merchant_id = credentials.required("merchant_id")?.to_owned();
        Ok(WorldpayConnector::assemble(
            manifest,
            base_url,
            token,
            merchant_id,
            transport,
        ))
    }
}

impl Provider for Worldpay {
    const ID: &'static str = "worldpay";
    const DISPLAY_NAME: &'static str = "Worldpay";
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
        CredentialField::secret("token", &["WORLDPAY_TOKEN"]),
        CredentialField::plain("merchant_id", &["WORLDPAY_MERCHANT_ID"]).required(),
        CredentialField::url("base_url", &["WORLDPAY_BASE_URL"]).default(DEFAULT_WORLDPAY_BASE_URL),
    ];

    fn sandbox(credentials: &Credentials) -> bool {
        let _ = credentials;
        true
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
    use serde_json::{Value, json};

    use super::{Worldpay, WorldpayConnector};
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
        credentials.insert("token", "worldpay_bearer_token", true);
        credentials.insert("merchant_id", "MERCHANT_1", false);
        credentials.insert("base_url", "https://try.access.worldpay.test", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> WorldpayConnector {
        Worldpay::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_250, "USD", "token_4111")
    }

    fn success() -> (u16, Value) {
        (
            200,
            json!({"paymentId": "pay_123", "status": "authorized", "outcome": "authorized"}),
        )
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

        assert_eq!(manifest.id(), "worldpay");
        assert_eq!(manifest.display_name(), "Worldpay");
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
    async fn authorize_posts_worldpay_payment_shape() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "pay_123");
        assert_eq!(response.status, "authorized");

        let call = transport.last();
        assert_eq!(call.url, "https://try.access.worldpay.test/payments");
        assert_eq!(call.body["amount"]["value"], 1_250);
        assert_eq!(call.body["amount"]["currency"], "USD");
        assert_eq!(call.body["paymentMethod"]["type"], "card");
        assert_eq!(call.body["paymentMethod"]["token"], "token_4111");
        assert_eq!(call.body["reference"], "idem-1");
        assert_eq!(call.body["merchant"]["entity"], "MERCHANT_1");
        assert_eq!(
            header(&call, "Authorization"),
            Some("Bearer worldpay_bearer_token".to_owned())
        );
        assert_eq!(header(&call, "Idempotency-Key"), Some("idem-1".to_owned()));
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
    }

    #[tokio::test]
    async fn capture_uses_captures_path_and_amount_body() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "EUR", "pay_123");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://try.access.worldpay.test/payments/pay_123/captures"
        );
        assert_eq!(call.body["amount"]["value"], 500);
        assert_eq!(call.body["amount"]["currency"], "EUR");
        assert_eq!(call.body["reference"], "idem-2");
        assert_eq!(call.body["merchant"]["entity"], "MERCHANT_1");
    }

    #[tokio::test]
    async fn void_uses_cancel_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "pay_123");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://try.access.worldpay.test/payments/pay_123/cancel"
        );
        assert_eq!(call.body["reference"], "idem-3");
    }

    #[tokio::test]
    async fn refund_posts_to_refunds_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "pay_123");

        connector.refund(&request).await.expect("refund");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://try.access.worldpay.test/payments/pay_123/refunds"
        );
        assert_eq!(call.body["amount"]["value"], 250);
    }

    #[tokio::test]
    async fn payout_posts_to_payouts() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "payout_1", "status": "pending"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 900, "GBP", "token_4111");

        let response = connector.payout(&request).await.expect("payout");
        assert_eq!(response.provider_reference, "payout_1");
        let call = transport.last();
        assert_eq!(call.url, "https://try.access.worldpay.test/payouts");
        assert_eq!(call.body["amount"]["value"], 900);
        assert_eq!(call.body["amount"]["currency"], "GBP");
        assert_eq!(call.body["paymentMethod"]["token"], "token_4111");
    }

    #[tokio::test]
    async fn extracts_reference_from_payment_id_or_id() {
        for (body, expected) in [
            (
                json!({"paymentId": "pay_from_payment_id"}),
                "pay_from_payment_id",
            ),
            (json!({"id": "pay_from_id"}), "pay_from_id"),
        ] {
            let transport = Arc::new(FakeTransport::new(200, body));
            let connector = connector(transport);
            let response = connector.authorize(&request()).await.expect("authorize");
            assert_eq!(response.provider_reference, expected);
        }
    }

    #[tokio::test]
    async fn maps_worldpay_error_json() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({
                "errorName": "invalidCardNumber",
                "message": "Invalid card number",
                "validationErrors": [{"errorName": "invalidCardNumber"}],
            }),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "invalidCardNumber");
        assert_eq!(error.message(), "Invalid card number");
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
        let request = ConnectorRequest::new("", 1_000, "USD", "token_4111");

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
            .expect_err("missing identifier");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_token() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("worldpay_bearer_token"));
        assert!(rendered.contains("<redacted>"));
    }
}
