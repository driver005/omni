use std::sync::Arc;

use async_trait::async_trait;
use connector::{
    Connector, ConnectorError, ConnectorManifest, ConnectorRequest, ConnectorResponse,
    HttpTransport,
};
use serde_json::{Map, Value, json};

use crate::adyen_connector_builder::AdyenConnectorBuilder;

/// Adyen API root used when `ADYEN_BASE_URL` is unset.
pub const DEFAULT_ADYEN_BASE_URL: &str = "https://checkout-test.adyen.com";

/// Merchant account sent when neither the builder nor the request overrides it.
pub const DEFAULT_ADYEN_MERCHANT_ACCOUNT: &str = "OmniMerchantAccount";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["USD", "EUR", "GBP"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["US", "GB", "DE", "FR", "NL"];

/// Adyen connector over the provider-neutral [`Connector`] surface.
///
/// The API key is never serialized or logged; [`std::fmt::Debug`] redacts it. Every call
/// carries the caller's idempotency key as the Adyen `reference` and as the
/// `Idempotency-Key` header.
pub struct AdyenConnector {
    manifest: ConnectorManifest,
    base_url: String,
    api_key: String,
    merchant_account: String,
    transport: Arc<dyn HttpTransport>,
}

impl AdyenConnector {
    /// Starts a builder with the required API key.
    #[must_use]
    pub fn builder(api_key: impl Into<String>) -> AdyenConnectorBuilder {
        AdyenConnectorBuilder::new(api_key)
    }

    /// Builds a connector from `ADYEN_API_KEY`, `ADYEN_BASE_URL`, and `ADYEN_SANDBOX`.
    ///
    /// `ADYEN_SECRET_KEY` is accepted as an alias for the API key. `ADYEN_SANDBOX=false`
    /// disables the sandbox flag in the manifest; every other value keeps it enabled.
    pub fn from_env() -> Result<Self, ConnectorError> {
        let api_key = std::env::var("ADYEN_API_KEY")
            .or_else(|_| std::env::var("ADYEN_SECRET_KEY"))
            .map_err(|_| {
                ConnectorError::new("missing_api_key", "ADYEN_API_KEY is required", false)
            })?;
        let base_url = std::env::var("ADYEN_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_ADYEN_BASE_URL.to_owned());
        let sandbox = std::env::var("ADYEN_SANDBOX")
            .map(|value| !value.eq_ignore_ascii_case("false") && value != "0")
            .unwrap_or(true);
        Self::builder(api_key)
            .base_url(base_url)
            .sandbox(sandbox)
            .build()
    }

    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Merchant account used for requests without a metadata override.
    #[must_use]
    pub fn merchant_account(&self) -> &str {
        &self.merchant_account
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        api_key: String,
        merchant_account: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            api_key,
            merchant_account,
            transport,
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn headers(&self, idempotency_key: &str) -> Vec<(String, String)> {
        vec![
            ("x-API-key".to_owned(), self.api_key.clone()),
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
            .get("pspReference")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "invalid_provider_response",
                    "provider response is missing a pspReference",
                    false,
                )
            })?;
        let provider_status = body
            .get("status")
            .or_else(|| body.get("resultCode"))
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

    fn amount(&self, request: &ConnectorRequest) -> Value {
        json!({
            "value": request.amount_minor,
            "currency": request.currency,
        })
    }

    fn payment_method(request: &ConnectorRequest) -> Value {
        json!({
            "type": "scheme",
            "encryptedCardNumber": request.payment_method_token,
        })
    }

    fn resolve_merchant_account(&self, request: &ConnectorRequest) -> String {
        request
            .metadata
            .get("merchant_account")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| self.merchant_account.clone(), str::to_owned)
    }

    fn metadata(&self, request: &ConnectorRequest) -> Option<Value> {
        let values = request.metadata.as_object()?;
        let mut object = Map::new();
        for (key, value) in values {
            if key == "merchant_account" {
                continue;
            }
            if let Some(text) = Self::scalar_text(value) {
                object.insert(key.clone(), Value::String(text));
            }
        }
        (!object.is_empty()).then_some(Value::Object(object))
    }

    fn payment_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        body.insert("amount".to_owned(), self.amount(request));
        body.insert("paymentMethod".to_owned(), Self::payment_method(request));
        body.insert(
            "reference".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        body.insert(
            "merchantAccount".to_owned(),
            json!(self.resolve_merchant_account(request)),
        );
        if let Some(metadata) = self.metadata(request) {
            body.insert("metadata".to_owned(), metadata);
        }
        Value::Object(body)
    }

    fn amount_body(&self, request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        body.insert("amount".to_owned(), self.amount(request));
        body.insert(
            "reference".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        body.insert(
            "merchantAccount".to_owned(),
            json!(self.resolve_merchant_account(request)),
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
        body.insert(
            "merchantAccount".to_owned(),
            json!(self.resolve_merchant_account(request)),
        );
        if let Some(metadata) = self.metadata(request) {
            body.insert("metadata".to_owned(), metadata);
        }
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
        format!("/v71/payments/{reference}/{action}")
    }
}

#[async_trait]
impl Connector for AdyenConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        self.post("/v71/payments", request, self.payment_body(request))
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
            &Self::payment_path(&request.payment_method_token, "cancels"),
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
        self.post("/v71/payouts", request, self.payment_body(request))
            .await
    }
}

impl std::fmt::Debug for AdyenConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AdyenConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("merchant_account", &self.merchant_account)
            .field("api_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use connector::{Capability, Connector, ConnectorError, ConnectorRequest, HttpTransport};
    use serde_json::{Value, json};

    use super::AdyenConnector;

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

    fn connector(transport: Arc<FakeTransport>) -> AdyenConnector {
        AdyenConnector::builder("adyen_api_key_secret")
            .base_url("https://checkout-test.adyen.test/")
            .merchant_account("TestMerchant")
            .sandbox(true)
            .transport(transport)
            .build()
            .expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "USD", "test_4111111111111111")
            .with_metadata(json!({"order": "42", "attempt": 2}))
    }

    fn success() -> (u16, Value) {
        (
            200,
            json!({"pspReference": "psp_123", "status": "Authorised", "resultCode": "Authorised"}),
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

        assert_eq!(manifest.id(), "adyen");
        assert_eq!(manifest.display_name(), "Adyen");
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
    async fn authorize_posts_adyen_payment_shape() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "psp_123");
        assert_eq!(response.status, "Authorised");

        let call = transport.last();
        assert_eq!(call.url, "https://checkout-test.adyen.test/v71/payments");
        assert_eq!(call.body["amount"]["value"], 1_000);
        assert_eq!(call.body["amount"]["currency"], "USD");
        assert_eq!(call.body["paymentMethod"]["type"], "scheme");
        assert_eq!(
            call.body["paymentMethod"]["encryptedCardNumber"],
            "test_4111111111111111"
        );
        assert_eq!(call.body["reference"], "idem-1");
        assert_eq!(call.body["merchantAccount"], "TestMerchant");
        assert_eq!(call.body["metadata"]["order"], "42");
        assert_eq!(call.body["metadata"]["attempt"], "2");
        assert_eq!(
            header(&call, "x-API-key"),
            Some("adyen_api_key_secret".to_owned())
        );
        assert_eq!(header(&call, "Idempotency-Key"), Some("idem-1".to_owned()));
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
    }

    #[tokio::test]
    async fn capture_uses_payment_captures_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "USD", "psp_123");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://checkout-test.adyen.test/v71/payments/psp_123/captures"
        );
        assert_eq!(call.body["amount"]["value"], 500);
    }

    #[tokio::test]
    async fn void_uses_cancels_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "psp_123");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://checkout-test.adyen.test/v71/payments/psp_123/cancels"
        );
    }

    #[tokio::test]
    async fn refund_posts_to_refunds() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"pspReference": "psp_refund", "status": "received"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "psp_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "psp_refund");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://checkout-test.adyen.test/v71/payments/psp_123/refunds"
        );
        assert_eq!(call.body["amount"]["value"], 250);
    }

    #[tokio::test]
    async fn payout_posts_to_payouts() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"pspReference": "psp_payout", "status": "pending"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 900, "EUR", "test_4111");

        let response = connector.payout(&request).await.expect("payout");
        assert_eq!(response.status, "pending");
        let call = transport.last();
        assert_eq!(call.url, "https://checkout-test.adyen.test/v71/payouts");
        assert_eq!(call.body["amount"]["currency"], "EUR");
        assert_eq!(
            call.body["paymentMethod"]["encryptedCardNumber"],
            "test_4111"
        );
    }

    #[tokio::test]
    async fn maps_adyen_error_json() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({
                "message": "Invalid card number",
                "errorCode": "14_6",
                "status": 422,
                "errorType": "validation",
            }),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "14_6");
        assert_eq!(error.message(), "Invalid card number");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn error_code_falls_back_to_status() {
        let transport = Arc::new(FakeTransport::new(
            400,
            json!({"message": "bad request", "status": 400}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "400");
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
        let request = ConnectorRequest::new("", 1_000, "USD", "test_4111");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(200, json!({"status": "Authorised"})));
        let connector = connector(transport);
        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing pspReference");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("adyen_api_key_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
