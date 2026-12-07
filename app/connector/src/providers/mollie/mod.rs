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
use serde_json::{Map, Value, json};

use crate::money_amount::MoneyAmount;
use crate::providers::mollie::error_mapper::MollieErrorMapper;

/// Mollie API root used when `MOLLIE_BASE_URL` is unset.
pub const DEFAULT_MOLLIE_BASE_URL: &str = "https://api.mollie.com/v2";

/// Currencies the manifest advertises.
pub(crate) const CURRENCIES: &[&str] = &["EUR", "GBP", "USD", "CHF", "PLN"];

/// Countries the manifest advertises.
pub(crate) const COUNTRIES: &[&str] = &["NL", "BE", "DE", "FR", "GB", "US"];

/// The shared transport only posts, so the void route advertises `DELETE` in a header.
const METHOD_OVERRIDE_HEADER: &str = "X-HTTP-Method-Override";

/// Mollie connector over the provider-neutral [`Connector`] surface.
///
/// The API key is never serialized or logged; [`std::fmt::Debug`] redacts it. Every call
/// carries the caller's idempotency key in the `Idempotency-Key` header, and every amount is
/// converted from minor units to Mollie's decimal string form.
pub struct MollieConnector {
    manifest: ConnectorManifest,
    base_url: String,
    api_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl MollieConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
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
        self.response(status, response)
    }

    fn response(&self, status: u16, body: Value) -> Result<ConnectorResponse, ConnectorError> {
        if !(200..300).contains(&status) {
            return Err(MollieErrorMapper::map(status, &body));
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
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("unknown");
        Ok(ConnectorResponse::new(
            reference.to_owned(),
            provider_status.to_owned(),
            body,
        ))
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

    fn description(request: &ConnectorRequest) -> String {
        request
            .metadata
            .get("description")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map_or_else(|| "Omni payment".to_owned(), str::to_owned)
    }

    fn redirect_url(request: &ConnectorRequest) -> Option<String> {
        request
            .metadata
            .get("redirect_url")
            .or_else(|| request.metadata.get("redirectUrl"))
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map(str::to_owned)
    }

    fn payment_path(reference: &str, action: Option<&str>) -> String {
        action.map_or_else(
            || format!("/payments/{reference}"),
            |action| format!("/payments/{reference}/{action}"),
        )
    }

    fn amount_body(request: &ConnectorRequest) -> Result<Value, ConnectorError> {
        let mut body = Map::new();
        if request.amount_minor > 0 {
            body.insert(
                "amount".to_owned(),
                Self::amount(request)?.as_value_currency(),
            );
        }
        Ok(Value::Object(body))
    }
}

#[async_trait]
impl Connector for MollieConnector {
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
        let idempotency_key = request.idempotency_key.clone();
        let mut body = Map::new();
        body.insert("amount".to_owned(), amount.as_value_currency());
        body.insert("description".to_owned(), json!(Self::description(request)));
        body.insert("method".to_owned(), json!("creditcard"));
        body.insert(
            "metadata".to_owned(),
            json!({"idempotency_key": idempotency_key}),
        );
        if let Some(redirect_url) = Self::redirect_url(request) {
            body.insert("redirectUrl".to_owned(), json!(redirect_url));
        }
        self.post("/payments", None, request, Value::Object(body))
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
        let path = Self::payment_path(&request.payment_method_token, Some("captures"));
        self.post(&path, None, request, Self::amount_body(request)?)
            .await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let path = Self::payment_path(&request.payment_method_token, None);
        self.post(&path, Some("DELETE"), request, json!({})).await
    }

    async fn refund(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        Self::require_positive_amount(request)?;
        let amount = Self::amount(request)?;
        let body = json!({
            "amount": amount.as_value_currency(),
            "description": Self::description(request),
        });
        let path = Self::payment_path(&request.payment_method_token, Some("refunds"));
        self.post(&path, None, request, body).await
    }
}

impl std::fmt::Debug for MollieConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MollieConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("api_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Mollie provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Mollie;

impl Mollie {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<MollieConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_MOLLIE_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let api_key = credentials.required("api_key")?.to_owned();
        Ok(MollieConnector::assemble(
            manifest, base_url, api_key, transport,
        ))
    }
}

impl Provider for Mollie {
    const ID: &'static str = "mollie";
    const DISPLAY_NAME: &'static str = "Mollie";
    const OPERATIONS: &'static [Operation] = &[
        Operation::Authorize,
        Operation::Capture,
        Operation::Void,
        Operation::Refund,
    ];
    const CURRENCIES: &'static [&'static str] = CURRENCIES;
    const COUNTRIES: &'static [&'static str] = COUNTRIES;
    const CREDENTIALS: &'static [CredentialField] = &[
        CredentialField::secret("api_key", &["MOLLIE_API_KEY"]),
        CredentialField::url("base_url", &["MOLLIE_BASE_URL"]).default(DEFAULT_MOLLIE_BASE_URL),
    ];

    fn sandbox(credentials: &Credentials) -> bool {
        let _ = credentials;
        false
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

    use super::{METHOD_OVERRIDE_HEADER, Mollie, MollieConnector};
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
        credentials.insert("api_key", "test_mollie_api_key", true);
        credentials.insert("base_url", "https://api.mollie.test/v2", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> MollieConnector {
        Mollie::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_234, "EUR", "pm_card").with_metadata(
            json!({"description": "Order 42", "redirect_url": "https://shop.test/return"}),
        )
    }

    fn success() -> (u16, Value) {
        (201, json!({"id": "tr_123", "status": "open"}))
    }

    fn header(call: &Call, name: &str) -> Option<String> {
        call.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    }

    #[test]
    fn manifest_advertises_payment_operations() {
        let connector = connector(Arc::new(FakeTransport::new(200, json!({}))));
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "mollie");
        assert_eq!(manifest.display_name(), "Mollie");
        assert_eq!(manifest.currencies(), ["EUR", "GBP", "USD", "CHF", "PLN"]);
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
    async fn authorize_posts_mollie_payment_shape() {
        let transport = Arc::new(FakeTransport::new(success().0, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "tr_123");
        assert_eq!(response.status, "open");

        let call = transport.last();
        assert_eq!(call.url, "https://api.mollie.test/v2/payments");
        assert_eq!(call.body["amount"]["value"], "12.34");
        assert_eq!(call.body["amount"]["currency"], "EUR");
        assert_eq!(call.body["description"], "Order 42");
        assert_eq!(call.body["method"], "creditcard");
        assert_eq!(call.body["metadata"]["idempotency_key"], "idem-1");
        assert_eq!(call.body["redirectUrl"], "https://shop.test/return");
        assert_eq!(
            header(&call, "Authorization"),
            Some("Bearer test_mollie_api_key".to_owned())
        );
        assert_eq!(header(&call, "Idempotency-Key"), Some("idem-1".to_owned()));
    }

    #[tokio::test]
    async fn authorize_omits_redirect_url_and_defaults_description() {
        let transport = Arc::new(FakeTransport::new(success().0, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "GBP", "pm_card");

        connector.authorize(&request).await.expect("authorize");
        let call = transport.last();
        assert_eq!(call.body["amount"]["value"], "5.00");
        assert_eq!(call.body["description"], "Omni payment");
        assert!(call.body.get("redirectUrl").is_none());
    }

    #[tokio::test]
    async fn capture_posts_to_payment_captures() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"id": "cpt_123", "status": "pending"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 500, "EUR", "tr_123");

        let response = connector.capture(&request).await.expect("capture");
        assert_eq!(response.provider_reference, "cpt_123");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.mollie.test/v2/payments/tr_123/captures"
        );
        assert_eq!(call.body["amount"]["value"], "5.00");
    }

    #[tokio::test]
    async fn void_uses_the_delete_method_override() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "tr_123", "status": "canceled"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 0, "EUR", "tr_123");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(call.url, "https://api.mollie.test/v2/payments/tr_123");
        assert_eq!(
            header(&call, METHOD_OVERRIDE_HEADER),
            Some("DELETE".to_owned())
        );
        assert_eq!(call.body, json!({}));
    }

    #[tokio::test]
    async fn refund_posts_amount_and_description() {
        let transport = Arc::new(FakeTransport::new(
            201,
            json!({"id": "rf_123", "status": "pending"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 250, "EUR", "tr_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "rf_123");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.mollie.test/v2/payments/tr_123/refunds"
        );
        assert_eq!(call.body["amount"]["value"], "2.50");
        assert_eq!(call.body["description"], "Omni payment");
    }

    #[tokio::test]
    async fn maps_mollie_error_json() {
        let transport = Arc::new(FakeTransport::new(
            422,
            json!({
                "status": 422,
                "title": "Unprocessable Entity",
                "detail": "The amount is invalid.",
                "field": "amount",
            }),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("rejected");
        assert_eq!(error.code(), "Unprocessable Entity");
        assert_eq!(error.message(), "The amount is invalid.");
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
        let transport = Arc::new(FakeTransport::new(success().0, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("", 1_000, "EUR", "pm_card");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(200, json!({"status": "open"})));
        let connector = connector(transport);

        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing id");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_api_key() {
        let connector = connector(Arc::new(FakeTransport::new(200, json!({}))));
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("test_mollie_api_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
