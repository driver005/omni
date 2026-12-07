use crate::credential_field::CredentialField;
mod salt;
mod signature;
use crate::credentials::Credentials;
use crate::operation::Operation;
use crate::provider::Provider;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::{
    Connector, ConnectorError, ConnectorManifest, ConnectorRequest, ConnectorResponse,
    HttpTransport,
};
use async_trait::async_trait;
use serde_json::{Map, Value, json};

use crate::providers::rapyd::salt::RapydSalt;
use crate::providers::rapyd::signature::RapydSignature;

/// Rapyd API root used when `RAPYD_BASE_URL` is unset.
pub const DEFAULT_RAPYD_BASE_URL: &str = "https://sandboxapi.rapyd.net/v1";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["USD", "EUR", "GBP"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["US", "GB", "DE", "FR", "NL"];

/// Rapyd connector over the provider-neutral [`Connector`] surface.
///
/// The access key and secret key are never serialized or logged; [`std::fmt::Debug`] redacts
/// both. Every request carries the Rapyd `access_key`, `salt`, `timestamp`, and `signature`
/// headers, with the signature covering the exact JSON body sent on the wire.
pub struct RapydConnector {
    manifest: ConnectorManifest,
    base_url: String,
    access_key: String,
    secret_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl RapydConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Access key sent in the `access_key` header.
    #[must_use]
    pub fn access_key(&self) -> &str {
        &self.access_key
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        access_key: String,
        secret_key: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            access_key,
            secret_key,
            transport,
        }
    }

    /// Builds the absolute provider endpoint for `path`.
    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// Current unix timestamp in seconds.
    fn timestamp() -> String {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0)
            .to_string()
    }

    /// Builds the four signed Rapyd headers plus the JSON content type.
    fn headers(&self, path: &str, body: &str) -> Result<Vec<(String, String)>, ConnectorError> {
        let salt = RapydSalt::next();
        let timestamp = Self::timestamp();
        let signature = RapydSignature::sign(
            &self.secret_key,
            "post",
            path,
            &salt,
            &timestamp,
            &self.access_key,
            body,
        )?;
        Ok(vec![
            ("access_key".to_owned(), self.access_key.clone()),
            ("salt".to_owned(), salt),
            ("timestamp".to_owned(), timestamp),
            ("signature".to_owned(), signature),
            ("Content-Type".to_owned(), "application/json".to_owned()),
        ])
    }

    /// Posts a provider body after signing its exact JSON serialization.
    async fn post(&self, path: &str, body: Value) -> Result<ConnectorResponse, ConnectorError> {
        let body_text = serde_json::to_string(&body).map_err(|_| {
            ConnectorError::new(
                "serialization_error",
                "could not encode provider request body",
                false,
            )
        })?;
        let headers = self.headers(path, &body_text)?;
        let (status, response) = self
            .transport
            .post_json(&self.endpoint(path), &headers, body)
            .await?;
        self.response(status, response)
    }

    /// Converts a provider status and body into a success or a normalized error.
    fn response(&self, status: u16, body: Value) -> Result<ConnectorResponse, ConnectorError> {
        if !(200..300).contains(&status) {
            return Err(Self::provider_error(status, &body));
        }
        let reference = body
            .get("data")
            .and_then(|value| value.get("id"))
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "invalid_provider_response",
                    "provider response is missing a data.id",
                    false,
                )
            })?;
        let provider_status = body
            .get("data")
            .and_then(|value| value.get("status"))
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        Ok(ConnectorResponse::new(
            reference.to_owned(),
            provider_status.to_owned(),
            body,
        ))
    }

    /// Maps a Rapyd `status` error object onto a stable connector error.
    fn provider_error(status: u16, body: &Value) -> ConnectorError {
        let retryable = status == 429 || (500..=599).contains(&status);
        let error = body.get("status");
        let code = error
            .and_then(|value| value.get("error_code"))
            .and_then(Self::scalar_text)
            .unwrap_or_else(|| format!("http_{status}"));
        let message = error
            .and_then(|value| value.get("message"))
            .and_then(Value::as_str)
            .or_else(|| body.get("message").and_then(Value::as_str))
            .map_or_else(|| format!("provider returned HTTP {status}"), str::to_owned);
        ConnectorError::new(code, message, retryable)
    }

    /// Converts a scalar JSON value to its text form.
    fn scalar_text(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(flag) => Some(flag.to_string()),
            Value::Null | Value::Array(_) | Value::Object(_) => None,
        }
    }

    /// Builds the tokenized card payment method.
    fn payment_method(request: &ConnectorRequest) -> Value {
        json!({
            "type": "card",
            "fields": {
                "number": request.payment_method_token,
            },
        })
    }

    /// Builds the metadata carrying the caller's idempotency key.
    fn metadata(request: &ConnectorRequest) -> Value {
        json!({
            "merchant_defined": request.idempotency_key,
        })
    }

    /// Builds the flat Rapyd request body.
    fn payment_body(request: &ConnectorRequest) -> Value {
        let mut body = Map::new();
        body.insert("amount".to_owned(), json!(request.amount_minor));
        body.insert("currency".to_owned(), json!(request.currency.clone()));
        body.insert("payment_method".to_owned(), Self::payment_method(request));
        body.insert("metadata".to_owned(), Self::metadata(request));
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
impl Connector for RapydConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        Self::require_amount(request)?;
        self.post("/payments", Self::payment_body(request)).await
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
            &Self::payment_path(&request.payment_method_token, "capture"),
            Self::payment_body(request),
        )
        .await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.post(
            &Self::payment_path(&request.payment_method_token, "cancel"),
            Self::payment_body(request),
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
        self.post("/refunds", Self::payment_body(request)).await
    }

    async fn payout(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        Self::require_amount(request)?;
        self.post("/payouts", Self::payment_body(request)).await
    }
}

impl std::fmt::Debug for RapydConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RapydConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("access_key", &"<redacted>")
            .field("secret_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Rapyd provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Rapyd;

impl Rapyd {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<RapydConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_RAPYD_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let access_key = credentials.required("access_key")?.to_owned();
        let secret_key = credentials.required("secret_key")?.to_owned();
        Ok(RapydConnector::assemble(
            manifest, base_url, access_key, secret_key, transport,
        ))
    }
}

impl Provider for Rapyd {
    const ID: &'static str = "rapyd";
    const DISPLAY_NAME: &'static str = "Rapyd";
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
        CredentialField::plain("access_key", &["RAPYD_ACCESS_KEY"]).required(),
        CredentialField::secret("secret_key", &["RAPYD_SECRET_KEY"]),
        CredentialField::url("base_url", &["RAPYD_BASE_URL"]).default(DEFAULT_RAPYD_BASE_URL),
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

    use super::{Rapyd, RapydConnector};
    use crate::credentials::Credentials;
    use crate::providers::rapyd::signature::RapydSignature;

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
        credentials.insert("access_key", "rapyd_access", false);
        credentials.insert("secret_key", "rapyd_secret", true);
        credentials.insert("base_url", "https://sandboxapi.rapyd.test/v1", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> RapydConnector {
        Rapyd::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_250, "USD", "token_4111")
    }

    fn success() -> (u16, Value) {
        (
            200,
            json!({"status": {"error_code": ""}, "data": {"id": "pay_123", "status": "ACT"}}),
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

        assert_eq!(manifest.id(), "rapyd");
        assert_eq!(manifest.display_name(), "Rapyd");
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
    async fn authorize_posts_rapyd_payment_shape() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "pay_123");
        assert_eq!(response.status, "ACT");

        let call = transport.last();
        assert_eq!(call.url, "https://sandboxapi.rapyd.test/v1/payments");
        assert_eq!(call.body["amount"], 1_250);
        assert_eq!(call.body["currency"], "USD");
        assert_eq!(call.body["payment_method"]["type"], "card");
        assert_eq!(
            call.body["payment_method"]["fields"]["number"],
            "token_4111"
        );
        assert_eq!(call.body["metadata"]["merchant_defined"], "idem-1");
    }

    #[tokio::test]
    async fn signs_every_rapyd_request_with_all_four_headers() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        connector.authorize(&request()).await.expect("authorize");
        let call = transport.last();

        let access_key = header(&call, "access_key").expect("access_key");
        let salt = header(&call, "salt").expect("salt");
        let timestamp = header(&call, "timestamp").expect("timestamp");
        let signature = header(&call, "signature").expect("signature");

        assert_eq!(access_key, "rapyd_access");
        assert_eq!(salt.len(), 32);
        assert!(salt.chars().all(|value| value.is_ascii_hexdigit()));
        assert!(timestamp.chars().all(|value| value.is_ascii_digit()));
        assert_eq!(signature.len(), 64);
        assert!(signature.chars().all(|value| value.is_ascii_hexdigit()));

        let body_text = serde_json::to_string(&call.body).expect("body json");
        let expected = RapydSignature::sign(
            "rapyd_secret",
            "post",
            "/payments",
            &salt,
            &timestamp,
            &access_key,
            &body_text,
        )
        .expect("expected signature");
        assert_eq!(signature, expected);
        assert_eq!(
            header(&call, "Content-Type"),
            Some("application/json".to_owned())
        );
    }

    #[tokio::test]
    async fn capture_uses_capture_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "EUR", "pay_123");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://sandboxapi.rapyd.test/v1/payments/pay_123/capture"
        );
        assert_eq!(call.body["amount"], 500);
        assert_eq!(call.body["currency"], "EUR");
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
            "https://sandboxapi.rapyd.test/v1/payments/pay_123/cancel"
        );
    }

    #[tokio::test]
    async fn refund_posts_to_refunds() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "pay_123");

        connector.refund(&request).await.expect("refund");
        let call = transport.last();
        assert_eq!(call.url, "https://sandboxapi.rapyd.test/v1/refunds");
        assert_eq!(call.body["amount"], 250);
    }

    #[tokio::test]
    async fn payout_posts_to_payouts() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 900, "GBP", "token_4111");

        connector.payout(&request).await.expect("payout");
        let call = transport.last();
        assert_eq!(call.url, "https://sandboxapi.rapyd.test/v1/payouts");
        assert_eq!(call.body["amount"], 900);
        assert_eq!(call.body["currency"], "GBP");
    }

    #[tokio::test]
    async fn extracts_reference_from_data_id() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"data": {"id": "payment_abc", "status": "CLO"}}),
        ));
        let connector = connector(transport);
        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "payment_abc");
        assert_eq!(response.status, "CLO");
    }

    #[tokio::test]
    async fn maps_rapyd_status_error() {
        let transport = Arc::new(FakeTransport::new(
            400,
            json!({
                "status": {
                    "error_code": "ERROR_INVALID_CARD",
                    "message": "Invalid card number",
                }
            }),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "ERROR_INVALID_CARD");
        assert_eq!(error.message(), "Invalid card number");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn error_code_falls_back_to_http_status() {
        let transport = Arc::new(FakeTransport::new(401, json!({})));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "http_401");
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn classifies_retryable_provider_statuses() {
        for status in [429, 500, 503] {
            let transport = Arc::new(FakeTransport::new(
                status,
                json!({"status": {"error_code": "busy"}}),
            ));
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
    async fn rejects_success_body_without_data_id() {
        let transport = Arc::new(FakeTransport::new(200, json!({"data": {"status": "ACT"}})));
        let connector = connector(transport);
        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing data id");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_both_keys() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("rapyd_access"));
        assert!(!rendered.contains("rapyd_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
