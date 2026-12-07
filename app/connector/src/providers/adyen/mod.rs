use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{Map, Value, json};

use crate::core::{
    Connector, ConnectorError, ConnectorManifest, ConnectorRequest, ConnectorResponse,
    HttpTransport,
};
use crate::credential_field::CredentialField;
use crate::credentials::Credentials;
use crate::operation::Operation;
use crate::provider::Provider;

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

/// Adyen provider descriptor.
///
/// Everything routing and the worker need is declared here: the id doubles as the task namespace,
/// the operations bound the claimable verbs, and the credentials drive the loader.
#[derive(Debug, Default, Clone, Copy)]
pub struct Adyen;

impl Provider for Adyen {
    const ID: &'static str = "adyen";
    const DISPLAY_NAME: &'static str = "Adyen";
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
        CredentialField::secret("api_key", &["ADYEN_API_KEY", "ADYEN_SECRET_KEY"]),
        CredentialField::url("base_url", &["ADYEN_BASE_URL"]).default(DEFAULT_ADYEN_BASE_URL),
        CredentialField::flag("sandbox", &["ADYEN_SANDBOX"]),
    ];

    fn build(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<Arc<dyn Connector>, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_ADYEN_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let api_key = credentials.required("api_key")?.to_owned();
        let merchant_account = DEFAULT_ADYEN_MERCHANT_ACCOUNT.to_owned();
        Ok(Arc::new(AdyenConnector::assemble(
            manifest,
            base_url,
            api_key,
            merchant_account,
            transport,
        )))
    }
}

#[cfg(test)]
mod provider_tests {
    use std::sync::Arc;

    use crate::core::{Capability, HttpTransport};
    use crate::credentials::Credentials;
    use crate::provider::Provider;
    use crate::providers::adyen::Adyen;

    fn credentials(sandbox: &str) -> Credentials {
        let mut credentials = Credentials::new();
        credentials.insert("api_key", "k", true);
        credentials.insert("base_url", "https://checkout-test.adyen.test", false);
        credentials.insert("sandbox", sandbox, false);
        credentials
    }

    #[test]
    fn manifest_is_derived_from_provider_constants() {
        let manifest = Adyen::manifest(&credentials("false")).expect("manifest");
        assert_eq!(manifest.id(), "adyen");
        assert_eq!(manifest.display_name(), "Adyen");
        assert_eq!(manifest.currencies(), ["USD", "EUR", "GBP"]);
        assert_eq!(manifest.countries(), ["US", "GB", "DE", "FR", "NL"]);
        assert!(!manifest.sandbox());
        for operation in Adyen::OPERATIONS {
            assert!(manifest.supports(operation.capability()));
        }
    }

    #[test]
    fn task_types_are_namespaced_and_closed() {
        let task_types = Adyen::task_types();
        assert_eq!(
            task_types,
            [
                "adyen.authorize",
                "adyen.capture",
                "adyen.void",
                "adyen.refund",
                "adyen.payout",
            ]
        );
        assert!(Adyen::accepts_task_type("adyen.capture"));
        assert!(!Adyen::accepts_task_type("stripe.capture"));
        assert!(!Adyen::accepts_task_type("adyen.dispute"));
    }

    #[test]
    fn declares_one_secret_and_no_optional_gaps() {
        let secrets: Vec<&str> = Adyen::CREDENTIALS
            .iter()
            .filter(|field| field.is_secret())
            .map(|field| field.key())
            .collect();
        assert_eq!(secrets, ["api_key"]);
        assert!(
            Adyen::CREDENTIALS
                .iter()
                .find(|field| field.key() == "api_key")
                .expect("api_key")
                .is_required()
        );
    }

    #[test]
    fn build_returns_a_connector_with_the_declared_manifest() {
        struct NoHttp;

        #[async_trait::async_trait]
        impl HttpTransport for NoHttp {
            async fn post_json(
                &self,
                _url: &str,
                _headers: &[(String, String)],
                _body: serde_json::Value,
            ) -> Result<(u16, serde_json::Value), crate::core::ConnectorError> {
                Ok((200, serde_json::json!({"pspReference": "psp_1"})))
            }
        }

        let transport: Arc<dyn HttpTransport> = Arc::new(NoHttp);
        let connector = Adyen::build(&credentials("true"), transport).expect("connector");
        assert_eq!(connector.manifest().id(), "adyen");
        assert!(connector.manifest().supports(Capability::Authorize));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use serde_json::{Value, json};

    use crate::core::{Capability, Connector, ConnectorError, ConnectorRequest, HttpTransport};
    use crate::credentials::Credentials;
    use crate::provider::Provider;

    use super::{Adyen, AdyenConnector};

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
        credentials.insert("api_key", "adyen_api_key_secret", true);
        credentials.insert("base_url", "https://checkout-test.adyen.test", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> AdyenConnector {
        AdyenConnector::assemble(
            Adyen::manifest(&credentials()).expect("manifest"),
            "https://checkout-test.adyen.test".to_owned(),
            "adyen_api_key_secret".to_owned(),
            "TestMerchant".to_owned(),
            transport,
        )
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
