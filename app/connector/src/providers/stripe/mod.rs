use crate::credential_field::CredentialField;
use crate::credentials::Credentials;
use crate::operation::Operation;
use crate::provider::Provider;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{Map, Value, json};

use crate::core::connector::Connector;
use crate::core::connector_error::ConnectorError;
use crate::core::connector_manifest::ConnectorManifest;
use crate::core::connector_request::ConnectorRequest;
use crate::core::connector_response::ConnectorResponse;
use crate::core::http_transport::HttpTransport;

/// Stripe API root used when `STRIPE_BASE_URL` is unset.
pub const DEFAULT_STRIPE_BASE_URL: &str = "https://api.stripe.com";

/// Currencies Stripe settles without special activation.
pub(crate) const CURRENCIES: &[&str] = &[
    "USD", "EUR", "GBP", "CAD", "AUD", "CHF", "SEK", "NOK", "DKK", "JPY", "SGD", "HKD", "NZD",
];

/// Countries with standard Stripe availability.
pub(crate) const COUNTRIES: &[&str] = &[
    "US", "GB", "DE", "FR", "NL", "IE", "ES", "IT", "CA", "AU", "NZ", "SG", "HK", "JP",
];

/// Stripe connector over the provider-neutral [`Connector`] surface.
///
/// The secret key is never serialized or logged; [`std::fmt::Debug`] redacts it. Request
/// bodies are encoded as form fields and every call carries the caller's `Idempotency-Key`.
pub struct StripeConnector {
    manifest: ConnectorManifest,
    base_url: String,
    secret_key: String,
    transport: Arc<dyn HttpTransport>,
}

impl StripeConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        base_url: String,
        secret_key: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            base_url,
            secret_key,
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
                format!("Bearer {}", self.secret_key),
            ),
            ("Idempotency-Key".to_owned(), idempotency_key.to_owned()),
            (
                "Content-Type".to_owned(),
                "application/x-www-form-urlencoded".to_owned(),
            ),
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
            return Err(ConnectorError::from_provider_response(status, &body));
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

    fn add_metadata(&self, body: &mut Map<String, Value>, metadata: &Value) {
        let Some(object) = metadata.as_object() else {
            return;
        };
        for (key, value) in object {
            let text = match value {
                Value::String(text) => text.clone(),
                Value::Number(number) => number.to_string(),
                Value::Bool(flag) => flag.to_string(),
                Value::Null | Value::Array(_) | Value::Object(_) => continue,
            };
            body.insert(format!("metadata[{key}]"), Value::String(text));
        }
    }

    fn object(&self, request: &ConnectorRequest) -> Map<String, Value> {
        let mut body = Map::new();
        self.add_metadata(&mut body, &request.metadata);
        body
    }

    fn require_amount(&self, request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }

    fn stripe_path(resource: &str, reference: &str, action: &str) -> String {
        format!("/v1/{resource}/{reference}/{action}")
    }
}

#[async_trait]
impl Connector for StripeConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        let mut body = self.object(request);
        body.insert("amount".to_owned(), json!(request.amount_minor));
        body.insert(
            "currency".to_owned(),
            json!(request.currency.to_ascii_lowercase()),
        );
        body.insert(
            "payment_method".to_owned(),
            json!(request.payment_method_token),
        );
        body.insert("confirm".to_owned(), json!(true));
        self.post("/v1/payment_intents", request, Value::Object(body))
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
        let mut body = self.object(request);
        if request.amount_minor > 0 {
            body.insert("amount_to_capture".to_owned(), json!(request.amount_minor));
        }
        self.post(
            &Self::stripe_path("payment_intents", &request.payment_method_token, "capture"),
            request,
            Value::Object(body),
        )
        .await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let body = self.object(request);
        self.post(
            &Self::stripe_path("payment_intents", &request.payment_method_token, "cancel"),
            request,
            Value::Object(body),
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
        let mut body = self.object(request);
        body.insert(
            "payment_intent".to_owned(),
            json!(request.payment_method_token),
        );
        if request.amount_minor > 0 {
            body.insert("amount".to_owned(), json!(request.amount_minor));
        }
        self.post("/v1/refunds", request, Value::Object(body)).await
    }

    async fn cancel_payout(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let reference = request.payment_method_token.trim();
        if reference.is_empty() {
            return Err(ConnectorError::invalid_request(
                "payout reference is required",
            ));
        }
        self.post(
            &format!("/v1/payouts/{reference}/cancel"),
            request,
            json!({}),
        )
        .await
    }

    async fn sync(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        let reference = request.payment_method_token.trim();
        if reference.is_empty() {
            return Err(ConnectorError::invalid_request(
                "payment reference is required",
            ));
        }
        let path = if reference.starts_with("re_") {
            format!("/v1/refunds/{reference}")
        } else {
            format!("/v1/payment_intents/{reference}")
        };
        let (status, body) = self
            .transport
            .get_json(
                &self.endpoint(&path),
                &self.headers(&request.idempotency_key),
            )
            .await?;
        self.response(status, body)
    }

    async fn payout(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        let mut body = self.object(request);
        body.insert("amount".to_owned(), json!(request.amount_minor));
        body.insert(
            "currency".to_owned(),
            json!(request.currency.to_ascii_lowercase()),
        );
        body.insert(
            "destination".to_owned(),
            json!(request.payment_method_token),
        );
        self.post("/v1/payouts", request, Value::Object(body)).await
    }
}

impl std::fmt::Debug for StripeConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StripeConnector")
            .field("manifest", &self.manifest)
            .field("base_url", &self.base_url)
            .field("secret_key", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Stripe provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct Stripe;

impl Stripe {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<StripeConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_STRIPE_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let secret_key = credentials.required("secret_key")?.to_owned();
        Ok(StripeConnector::assemble(
            manifest, base_url, secret_key, transport,
        ))
    }
}

impl Provider for Stripe {
    const ID: &'static str = "stripe";
    const DISPLAY_NAME: &'static str = "Stripe";
    const OPERATIONS: &'static [Operation] = &[
        Operation::Authorize,
        Operation::Capture,
        Operation::Void,
        Operation::Refund,
        Operation::Payout,
    ];
    const CURRENCIES: &'static [&'static str] = CURRENCIES;
    const COUNTRIES: &'static [&'static str] = COUNTRIES;
    const SUPPORTS_SYNC: bool = true;
    const SUPPORTS_PAYOUT_CANCEL: bool = true;
    const CREDENTIALS: &'static [CredentialField] = &[
        CredentialField::secret("secret_key", &["STRIPE_SECRET_KEY"]),
        CredentialField::url("base_url", &["STRIPE_BASE_URL"]).default(DEFAULT_STRIPE_BASE_URL),
        CredentialField::flag("sandbox", &["STRIPE_SANDBOX"]),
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

    use async_trait::async_trait;
    use serde_json::{Value, json};

    use super::{Stripe, StripeConnector};
    use crate::core::capability::Capability;
    use crate::core::connector::Connector;
    use crate::core::connector_error::ConnectorError;
    use crate::core::connector_request::ConnectorRequest;
    use crate::core::http_transport::HttpTransport;
    use crate::credentials::Credentials;

    #[derive(Debug, Clone)]
    struct Call {
        method: String,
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
                method: "POST".to_owned(),
                url: url.to_owned(),
                headers: headers.to_vec(),
                body,
            });
            let response = self.response.lock().expect("response").clone();
            Ok(response)
        }

        async fn get_json(
            &self,
            url: &str,
            headers: &[(String, String)],
        ) -> Result<(u16, Value), ConnectorError> {
            self.calls.lock().expect("calls").push(Call {
                method: "GET".to_owned(),
                url: url.to_owned(),
                headers: headers.to_vec(),
                body: Value::Null,
            });
            let response = self.response.lock().expect("response").clone();
            Ok(response)
        }
    }

    fn credentials() -> Credentials {
        let mut credentials = Credentials::new();
        credentials.insert("secret_key", "sk_test_secret", true);
        credentials.insert("base_url", "https://api.stripe.test", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> StripeConnector {
        Stripe::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "USD", "pm_card")
            .with_metadata(json!({"order": "42", "attempt": 2}))
    }

    fn success() -> (u16, Value) {
        (200, json!({"id": "pi_123", "status": "requires_capture"}))
    }

    #[test]
    fn manifest_advertises_payment_operations() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "stripe");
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
    async fn authorize_sends_form_body_and_idempotency_header() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "pi_123");
        assert_eq!(response.status, "requires_capture");

        let call = transport.last();
        assert_eq!(call.url, "https://api.stripe.test/v1/payment_intents");
        assert_eq!(call.body["amount"], 1_000);
        assert_eq!(call.body["currency"], "usd");
        assert_eq!(call.body["payment_method"], "pm_card");
        assert_eq!(call.body["confirm"], true);
        assert_eq!(call.body["metadata[order]"], "42");
        assert_eq!(call.body["metadata[attempt]"], "2");
        assert!(
            call.headers
                .contains(&("Idempotency-Key".to_owned(), "idem-1".to_owned()))
        );
        assert!(call.headers.contains(&(
            "Authorization".to_owned(),
            "Bearer sk_test_secret".to_owned()
        )));
        assert!(call.headers.contains(&(
            "Content-Type".to_owned(),
            "application/x-www-form-urlencoded".to_owned()
        )));
    }

    #[tokio::test]
    async fn capture_uses_payment_intent_capture_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "USD", "pi_123");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.stripe.test/v1/payment_intents/pi_123/capture"
        );
        assert_eq!(call.body["amount_to_capture"], 500);
    }

    #[tokio::test]
    async fn void_uses_cancel_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "pi_123");

        connector.void(&request).await.expect("void");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://api.stripe.test/v1/payment_intents/pi_123/cancel"
        );
    }

    #[tokio::test]
    async fn refund_posts_to_refunds() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "re_123", "status": "succeeded"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "pi_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "re_123");
        let call = transport.last();
        assert_eq!(call.url, "https://api.stripe.test/v1/refunds");
        assert_eq!(call.body["payment_intent"], "pi_123");
        assert_eq!(call.body["amount"], 250);
    }

    #[tokio::test]
    async fn cancel_payout_posts_the_cancel_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "po_1", "status": "canceled"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-payout", 0, "USD", "po_1");

        let response = connector.cancel_payout(&request).await.expect("cancel");
        assert_eq!(response.provider_reference, "po_1");
        assert_eq!(response.status, "canceled");
        let call = transport.last();
        assert_eq!(call.url, "https://api.stripe.test/v1/payouts/po_1/cancel");
        assert_eq!(call.body, json!({}));
    }

    #[tokio::test]
    async fn cancel_payout_rejects_an_empty_reference() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-payout", 0, "USD", "");

        let error = connector
            .cancel_payout(&request)
            .await
            .expect_err("no reference");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn sync_gets_the_payment_intent() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "pi_sync_1", "status": "succeeded"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-sync", 0, "USD", "pi_sync_1");

        let response = connector.sync(&request).await.expect("sync");
        assert_eq!(response.provider_reference, "pi_sync_1");
        assert_eq!(response.status, "succeeded");

        let call = transport.last();
        assert_eq!(call.method, "GET");
        assert_eq!(
            call.url,
            "https://api.stripe.test/v1/payment_intents/pi_sync_1"
        );
        assert!(
            call.headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer sk_test_secret")
        );
    }

    #[tokio::test]
    async fn sync_reads_refunds_by_reference_prefix() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "re_sync_1", "status": "succeeded"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-sync", 0, "USD", "re_sync_1");

        let response = connector.sync(&request).await.expect("sync");
        assert_eq!(response.provider_reference, "re_sync_1");
        let call = transport.last();
        assert_eq!(call.method, "GET");
        assert_eq!(call.url, "https://api.stripe.test/v1/refunds/re_sync_1");
    }

    #[tokio::test]
    async fn sync_rejects_an_empty_reference() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-sync", 0, "USD", "  ");

        let error = connector.sync(&request).await.expect_err("no reference");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn payout_posts_to_payouts() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "po_123", "status": "pending"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 900, "EUR", "ba_123");

        let response = connector.payout(&request).await.expect("payout");
        assert_eq!(response.status, "pending");
        let call = transport.last();
        assert_eq!(call.url, "https://api.stripe.test/v1/payouts");
        assert_eq!(call.body["currency"], "eur");
        assert_eq!(call.body["destination"], "ba_123");
    }

    #[tokio::test]
    async fn maps_stripe_error_json() {
        let transport = Arc::new(FakeTransport::new(
            402,
            json!({"error": {"code": "card_declined", "message": "Card was declined.", "type": "card_error"}}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("declined");
        assert_eq!(error.code(), "card_declined");
        assert_eq!(error.message(), "Card was declined.");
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
        let request = ConnectorRequest::new("", 1_000, "USD", "pm_card");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_success_body_without_reference() {
        let transport = Arc::new(FakeTransport::new(200, json!({"status": "succeeded"})));
        let connector = connector(transport);
        let error = connector
            .authorize(&request())
            .await
            .expect_err("missing id");
        assert_eq!(error.code(), "invalid_provider_response");
    }

    #[test]
    fn debug_redacts_the_secret_key() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let rendered = format!("{connector:?}");
        assert!(!rendered.contains("sk_test_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
