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

/// Nuvei API root used when `NUVEI_BASE_URL` is unset.
pub const DEFAULT_NUVEI_BASE_URL: &str = "https://ppp-test.nuvei.com/ppp";

/// Transaction type used to authorize without settlement.
pub(crate) const AUTH_TRANSACTION: &str = "Auth";

/// Transaction type used to settle a captured authorization.
pub(crate) const SETTLE_TRANSACTION: &str = "Settle";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["USD", "EUR", "GBP", "CAD"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["US", "CA", "GB", "DE", "FR", "NL", "IE", "ES", "IT"];

/// Nuvei connector over the provider-neutral [`Connector`] surface.
///
/// The secret key is never serialized or logged; [`std::fmt::Debug`] redacts it. Merchant
/// credentials travel in the JSON body and every call carries the caller's idempotency key as
/// the Nuvei `clientRequestId`.
pub struct NuveiConnector {
    manifest: ConnectorManifest,
    base_url: String,
    merchant_id: String,
    merchant_site_id: String,
    #[expect(
        dead_code,
        reason = "validated by the builder and reserved for request checksums"
    )]
    secret_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl NuveiConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Merchant id sent with every request.
    #[must_use]
    pub fn merchant_id(&self) -> &str {
        &self.merchant_id
    }

    /// Merchant site id sent with every request.
    #[must_use]
    pub fn merchant_site_id(&self) -> &str {
        &self.merchant_site_id
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        merchant_id: String,
        merchant_site_id: String,
        secret_key: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            merchant_id,
            merchant_site_id,
            secret_key,
            transport,
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn headers(&self) -> Vec<(String, String)> {
        vec![("Content-Type".to_owned(), "application/json".to_owned())]
    }

    async fn post(&self, path: &str, body: Value) -> Result<ConnectorResponse, ConnectorError> {
        let (status, response) = self
            .transport
            .post_json(&self.endpoint(path), &self.headers(), body)
            .await?;
        self.response(status, response)
    }

    fn response(&self, status: u16, body: Value) -> Result<ConnectorResponse, ConnectorError> {
        if !(200..300).contains(&status) {
            return Err(Self::provider_error(status, &body));
        }
        let reference = body
            .get("transactionId")
            .and_then(Self::scalar_text)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "invalid_provider_response",
                    "provider response is missing transactionId",
                    false,
                )
            })?;
        let provider_status = body
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        Ok(ConnectorResponse::new(
            reference,
            provider_status.to_owned(),
            body,
        ))
    }

    fn provider_error(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let code = body
            .get("errCode")
            .and_then(Self::scalar_text)
            .unwrap_or_else(|| format!("http_{status}"));
        let message = body
            .get("reason")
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

    fn amount(amount_minor: i64) -> String {
        let major = amount_minor / 100;
        let minor = (amount_minor % 100).abs();
        format!("{major}.{minor:02}")
    }

    fn body(&self, request: &ConnectorRequest, extra: &[(&str, Value)]) -> Value {
        let mut body = Map::new();
        body.insert("merchantId".to_owned(), json!(self.merchant_id));
        body.insert("merchantSiteId".to_owned(), json!(self.merchant_site_id));
        body.insert(
            "clientRequestId".to_owned(),
            json!(request.idempotency_key.clone()),
        );
        for (key, value) in extra {
            body.insert((*key).to_owned(), value.clone());
        }
        Value::Object(body)
    }

    fn payment_body(&self, request: &ConnectorRequest, transaction_type: &str) -> Value {
        let amount = Self::amount(request.amount_minor);
        let currency = request.currency.clone();
        let token = request.payment_method_token.clone();
        self.body(
            request,
            &[
                ("amount", json!(amount)),
                ("currency", json!(currency)),
                ("transactionType", json!(transaction_type)),
                ("paymentOption", json!({"card": {"cardToken": token}})),
            ],
        )
    }

    fn amount_body(&self, request: &ConnectorRequest) -> Value {
        let amount = Self::amount(request.amount_minor);
        let currency = request.currency.clone();
        self.body(
            request,
            &[("amount", json!(amount)), ("currency", json!(currency))],
        )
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
impl Connector for NuveiConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        self.post("/payments", self.payment_body(request, AUTH_TRANSACTION))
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
        let body = self.payment_body(request, SETTLE_TRANSACTION);
        self.post(
            &Self::payment_path(&request.payment_method_token, "capture"),
            body,
        )
        .await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let body = self.body(request, &[]);
        self.post(
            &Self::payment_path(&request.payment_method_token, "void"),
            body,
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
        let body = self.amount_body(request);
        self.post(
            &Self::payment_path(&request.payment_method_token, "refund"),
            body,
        )
        .await
    }

    async fn payout(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        let body = self.payment_body(request, AUTH_TRANSACTION);
        self.post("/payout", body).await
    }
}

impl std::fmt::Debug for NuveiConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NuveiConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("merchant_id", &self.merchant_id)
            .field("merchant_site_id", &self.merchant_site_id)
            .field("secret_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Nuvei provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Nuvei;

impl Nuvei {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<NuveiConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_NUVEI_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let merchant_id = credentials.required("merchant_id")?.to_owned();
        let merchant_site_id = credentials.required("merchant_site_id")?.to_owned();
        let secret_key = credentials.required("secret_key")?.to_owned();
        Ok(NuveiConnector::assemble(
            manifest,
            base_url,
            merchant_id,
            merchant_site_id,
            secret_key,
            transport,
        ))
    }
}

impl Provider for Nuvei {
    const ID: &'static str = "nuvei";
    const DISPLAY_NAME: &'static str = "Nuvei";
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
        CredentialField::plain("merchant_id", &["NUVEI_MERCHANT_ID"]).required(),
        CredentialField::plain("merchant_site_id", &["NUVEI_MERCHANT_SITE_ID"]).required(),
        CredentialField::secret("secret_key", &["NUVEI_SECRET_KEY"]),
        CredentialField::url("base_url", &["NUVEI_BASE_URL"]).default(DEFAULT_NUVEI_BASE_URL),
        CredentialField::flag("sandbox", &["NUVEI_SANDBOX"]),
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

    use super::{Nuvei, NuveiConnector};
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
        credentials.insert("merchant_id", "merchant-1", false);
        credentials.insert("merchant_site_id", "site-1", false);
        credentials.insert("secret_key", "nuvei-secret-key", true);
        credentials.insert("base_url", "https://ppp-test.nuvei.test/ppp", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> NuveiConnector {
        Nuvei::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_234, "USD", "card-token-1")
    }

    fn success() -> (u16, Value) {
        (
            200,
            json!({"transactionId": "471123456", "status": "APPROVED", "errCode": "0"}),
        )
    }

    fn header(call: &Call, name: &str) -> Option<String> {
        call.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }

    #[test]
    fn manifest_advertises_payment_operations_with_payout() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "nuvei");
        assert_eq!(manifest.display_name(), "Nuvei");
        assert!(manifest.sandbox());
        assert_eq!(manifest.currencies(), ["USD", "EUR", "GBP", "CAD"]);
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
    async fn authorize_posts_nuvei_payment_shape() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "471123456");
        assert_eq!(response.status, "APPROVED");

        let call = transport.last();
        assert_eq!(call.url, "https://ppp-test.nuvei.test/ppp/payments");
        assert_eq!(call.body["merchantId"], "merchant-1");
        assert_eq!(call.body["merchantSiteId"], "site-1");
        assert_eq!(call.body["clientRequestId"], "idem-1");
        assert_eq!(call.body["amount"], "12.34");
        assert_eq!(call.body["currency"], "USD");
        assert_eq!(call.body["transactionType"], "Auth");
        assert_eq!(
            call.body["paymentOption"]["card"]["cardToken"],
            "card-token-1"
        );
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
        assert!(header(&call, "Authorization").is_none());
    }

    #[tokio::test]
    async fn capture_sets_settle_transaction_type() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "USD", "471123456");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://ppp-test.nuvei.test/ppp/payments/471123456/capture"
        );
        assert_eq!(call.body["transactionType"], "Settle");
        assert_eq!(call.body["amount"], "5.00");
    }

    #[tokio::test]
    async fn void_uses_payment_void_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "471123456");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://ppp-test.nuvei.test/ppp/payments/471123456/void"
        );
        assert_eq!(call.body["merchantId"], "merchant-1");
    }

    #[tokio::test]
    async fn refund_uses_payment_refund_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"transactionId": "471129999", "status": "APPROVED"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "471123456");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "471129999");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://ppp-test.nuvei.test/ppp/payments/471123456/refund"
        );
        assert_eq!(call.body["amount"], "2.50");
    }

    #[tokio::test]
    async fn payout_posts_to_payout() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"transactionId": "471120000", "status": "PENDING"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 900, "EUR", "card-token-1");

        let response = connector.payout(&request).await.expect("payout");
        assert_eq!(response.status, "PENDING");
        let call = transport.last();
        assert_eq!(call.url, "https://ppp-test.nuvei.test/ppp/payout");
        assert_eq!(call.body["currency"], "EUR");
    }

    #[tokio::test]
    async fn maps_nuvei_error_json() {
        let transport = Arc::new(FakeTransport::new(
            402,
            json!({"errCode": "1008", "reason": "Invalid card token"}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "1008");
        assert_eq!(error.message(), "Invalid card token");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn error_code_falls_back_to_status() {
        let transport = Arc::new(FakeTransport::new(400, json!({"reason": "bad request"})));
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
        let request = ConnectorRequest::new("", 1_000, "USD", "card-token-1");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(200, json!({"status": "APPROVED"})));
        let connector = connector(transport);
        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing transactionId");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_secret_key() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("nuvei-secret-key"));
        assert!(rendered.contains("<redacted>"));
    }
}
