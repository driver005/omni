use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use connector::{
    Connector, ConnectorError, ConnectorManifest, ConnectorRequest, ConnectorResponse,
    HttpTransport,
};
use serde_json::{Map, Value, json};

use crate::authorize_net_connector_builder::AuthorizeNetConnectorBuilder;

/// Authorize.net REST root used when `AUTHORIZE_NET_BASE_URL` is unset.
pub const DEFAULT_AUTHORIZE_NET_BASE_URL: &str = "https://apitest.authorize.net/rest/v1";

/// Payment descriptor Authorize.net requires for opaque payment data.
pub(crate) const OPAQUE_DATA_DESCRIPTOR: &str = "COMMON.ACCEPT.INAPP.PAYMENT";

/// Transaction type used to authorize and capture in one call.
pub(crate) const AUTH_CAPTURE_TRANSACTION: &str = "authCaptureTransaction";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["USD", "CAD", "GBP", "EUR"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["US", "CA", "GB", "DE", "FR", "NL", "IE", "ES", "IT"];

/// Authorize.net connector over the provider-neutral [`Connector`] surface.
///
/// The transaction key is never serialized or logged; [`std::fmt::Debug`] redacts it. Every
/// call authenticates with HTTP Basic and carries the caller's idempotency key as the
/// Authorize.net invoice number.
pub struct AuthorizeNetConnector {
    manifest: ConnectorManifest,
    base_url: String,
    api_login_id: String,
    transaction_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl AuthorizeNetConnector {
    /// Starts a builder with the required API login id and transaction key.
    #[must_use]
    pub fn builder(
        api_login_id: impl Into<String>,
        transaction_key: impl Into<String>,
    ) -> AuthorizeNetConnectorBuilder {
        AuthorizeNetConnectorBuilder::new(api_login_id, transaction_key)
    }

    /// Builds a connector from `AUTHORIZE_NET_LOGIN_ID`, `AUTHORIZE_NET_TRANSACTION_KEY`,
    /// `AUTHORIZE_NET_BASE_URL`, and `AUTHORIZE_NET_SANDBOX`.
    ///
    /// `AUTHORIZE_NET_SANDBOX=false` disables the sandbox flag in the manifest; every other
    /// value keeps it enabled. A missing login id or transaction key is rejected.
    pub fn from_env() -> Result<Self, ConnectorError> {
        let api_login_id = std::env::var("AUTHORIZE_NET_LOGIN_ID").map_err(|_| {
            ConnectorError::new(
                "missing_login_id",
                "AUTHORIZE_NET_LOGIN_ID is required",
                false,
            )
        })?;
        let transaction_key = std::env::var("AUTHORIZE_NET_TRANSACTION_KEY").map_err(|_| {
            ConnectorError::new(
                "missing_transaction_key",
                "AUTHORIZE_NET_TRANSACTION_KEY is required",
                false,
            )
        })?;
        let base_url = std::env::var("AUTHORIZE_NET_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_AUTHORIZE_NET_BASE_URL.to_owned());
        let sandbox = std::env::var("AUTHORIZE_NET_SANDBOX")
            .map(|value| !value.eq_ignore_ascii_case("false") && value != "0")
            .unwrap_or(true);
        Self::builder(api_login_id, transaction_key)
            .base_url(base_url)
            .sandbox(sandbox)
            .build()
    }

    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// API login id sent in the Basic credential pair.
    #[must_use]
    pub fn api_login_id(&self) -> &str {
        &self.api_login_id
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        api_login_id: String,
        transaction_key: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            api_login_id,
            transaction_key,
            transport,
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn headers(&self) -> Vec<(String, String)> {
        let credentials = format!("{}:{}", self.api_login_id, self.transaction_key);
        let encoded = BASE64.encode(credentials.as_bytes());
        vec![
            ("Authorization".to_owned(), format!("Basic {encoded}")),
            ("Content-Type".to_owned(), "application/json".to_owned()),
        ]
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
        let reference = Self::first_object(&body, &["transactionResponse"])
            .and_then(|transaction| transaction.get("transId"))
            .and_then(Self::scalar_text)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "invalid_provider_response",
                    "provider response is missing transactionResponse.transId",
                    false,
                )
            })?;
        let provider_status = Self::first_object(&body, &["messages"])
            .and_then(|messages| messages.get("resultCode"))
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
        let message = Self::first_entry(body, "messages", "message")
            .or_else(|| Self::first_entry(body, "errors", "errors"));
        let code = message
            .and_then(|entry| entry.get("code").or_else(|| entry.get("errorCode")))
            .and_then(Self::scalar_text)
            .unwrap_or_else(|| format!("http_{status}"));
        let text = message
            .and_then(|entry| entry.get("text").or_else(|| entry.get("errorText")))
            .and_then(Value::as_str)
            .map_or_else(|| format!("provider returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, text, retryable)
    }

    fn first_object<'a>(body: &'a Value, keys: &[&str]) -> Option<&'a Value> {
        keys.iter()
            .find_map(|key| body.get(*key))
            .and_then(|value| value.as_object().map(|_| value))
    }

    fn first_entry<'a>(body: &'a Value, section: &str, nested: &str) -> Option<&'a Value> {
        match body.get(section)? {
            Value::Array(entries) => entries.first(),
            Value::Object(object) => match object.get(nested)? {
                Value::Array(entries) => entries.first(),
                value @ Value::Object(_) => Some(value),
                _ => None,
            },
            Value::String(_) | Value::Number(_) | Value::Bool(_) | Value::Null => None,
        }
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

    fn transaction_request(&self, fields: &[(&str, Value)]) -> Value {
        let mut transaction = Map::new();
        for (key, value) in fields {
            transaction.insert((*key).to_owned(), value.clone());
        }
        json!({ "transactionRequest": Value::Object(transaction) })
    }

    fn require_amount(&self, request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }

    fn transaction_path(reference: &str, action: &str) -> String {
        format!("/transactions/{reference}/{action}")
    }
}

#[async_trait]
impl Connector for AuthorizeNetConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        let transaction = json!({
            "transactionType": AUTH_CAPTURE_TRANSACTION,
            "amount": Self::amount(request.amount_minor),
            "currencyCode": request.currency,
            "payment": {
                "opaqueData": {
                    "dataDescriptor": OPAQUE_DATA_DESCRIPTOR,
                    "dataValue": request.payment_method_token,
                }
            },
            "order": {
                "invoiceNumber": request.idempotency_key,
            }
        });
        let body = json!({ "createTransactionRequest": { "transactionRequest": transaction } });
        self.post("/transactions", body).await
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
        let body = self.transaction_request(&[
            ("amount", json!(Self::amount(request.amount_minor))),
            ("currencyCode", json!(request.currency)),
        ]);
        self.post(
            &Self::transaction_path(&request.payment_method_token, "capture"),
            body,
        )
        .await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.post(
            &Self::transaction_path(&request.payment_method_token, "void"),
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
        let body = self.transaction_request(&[
            ("amount", json!(Self::amount(request.amount_minor))),
            ("currencyCode", json!(request.currency)),
        ]);
        self.post(
            &Self::transaction_path(&request.payment_method_token, "refund"),
            body,
        )
        .await
    }
}

impl std::fmt::Debug for AuthorizeNetConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AuthorizeNetConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("api_login_id", &self.api_login_id)
            .field("transaction_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use connector::{Capability, Connector, ConnectorError, ConnectorRequest, HttpTransport};
    use serde_json::{Value, json};

    use super::AuthorizeNetConnector;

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

    fn connector(transport: Arc<FakeTransport>) -> AuthorizeNetConnector {
        AuthorizeNetConnector::builder("login-1", "txn-key-secret")
            .base_url("https://apitest.authorize.test/rest/v1/")
            .sandbox(true)
            .transport(transport)
            .build()
            .expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_234, "USD", "opaque-payment-data")
    }

    fn success() -> (u16, Value) {
        (
            200,
            json!({
                "transactionResponse": {"transId": "2148082825", "responseCode": "1"},
                "messages": {"resultCode": "Ok", "message": [{"code": "I00001", "text": "Successful."}]}
            }),
        )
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

        assert_eq!(manifest.id(), "authorize-net");
        assert_eq!(manifest.display_name(), "Authorize.net");
        assert!(manifest.sandbox());
        assert_eq!(manifest.currencies(), ["USD", "CAD", "GBP", "EUR"]);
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
    async fn authorize_posts_authorize_net_transaction_shape() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "2148082825");
        assert_eq!(response.status, "Ok");

        let call = transport.last();
        assert_eq!(
            call.url,
            "https://apitest.authorize.test/rest/v1/transactions"
        );
        let transaction = &call.body["createTransactionRequest"]["transactionRequest"];
        assert_eq!(transaction["transactionType"], "authCaptureTransaction");
        assert_eq!(transaction["amount"], "12.34");
        assert_eq!(transaction["currencyCode"], "USD");
        assert_eq!(
            transaction["payment"]["opaqueData"]["dataDescriptor"],
            "COMMON.ACCEPT.INAPP.PAYMENT"
        );
        assert_eq!(
            transaction["payment"]["opaqueData"]["dataValue"],
            "opaque-payment-data"
        );
        assert_eq!(transaction["order"]["invoiceNumber"], "idem-1");
    }

    #[tokio::test]
    async fn authorize_sends_basic_auth_header() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        connector.authorize(&request()).await.expect("authorize");
        let call = transport.last();
        // base64("login-1:txn-key-secret")
        assert_eq!(
            header(&call, "Authorization"),
            Some("Basic bG9naW4tMTp0eG4ta2V5LXNlY3JldA==".to_owned())
        );
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
    }

    #[tokio::test]
    async fn capture_uses_transaction_capture_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "USD", "2148082825");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://apitest.authorize.test/rest/v1/transactions/2148082825/capture"
        );
        assert_eq!(call.body["transactionRequest"]["amount"], "5.00");
    }

    #[tokio::test]
    async fn void_uses_transaction_void_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "2148082825");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://apitest.authorize.test/rest/v1/transactions/2148082825/void"
        );
    }

    #[tokio::test]
    async fn refund_uses_transaction_refund_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({
                "transactionResponse": {"transId": "2148082999"},
                "messages": {"resultCode": "Ok"}
            }),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "2148082825");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "2148082999");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://apitest.authorize.test/rest/v1/transactions/2148082825/refund"
        );
        assert_eq!(call.body["transactionRequest"]["amount"], "2.50");
    }

    #[tokio::test]
    async fn payout_is_unsupported() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let error = connector.payout(&request()).await.expect_err("payout");
        assert_eq!(error.code(), "unsupported_operation");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn maps_authorize_net_error_json() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({
                "messages": {
                    "resultCode": "Error",
                    "message": [{"code": "E00027", "text": "The transaction was unsuccessful."}]
                }
            }),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "E00027");
        assert_eq!(error.message(), "The transaction was unsuccessful.");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn maps_authorize_net_errors_array() {
        let transport = Arc::new(FakeTransport::new(
            400,
            json!({"errors": [{"errorCode": "E00003", "errorText": "Invalid request"}]}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "E00003");
        assert_eq!(error.message(), "Invalid request");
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
        let request = ConnectorRequest::new("", 1_000, "USD", "opaque-payment-data");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"messages": {"resultCode": "Ok"}}),
        ));
        let connector = connector(transport);
        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing transId");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_transaction_key() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("txn-key-secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
