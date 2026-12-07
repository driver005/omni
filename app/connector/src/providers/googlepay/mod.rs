use crate::credential_field::CredentialField;
mod error;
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

use crate::providers::googlepay::error::GooglePayError;

/// Wallet gateway root used when `GOOGLEPAY_BASE_URL` is unset.
pub const DEFAULT_GOOGLEPAY_BASE_URL: &str = "https://wallet-gateway.local/googlepay";

/// Rail identifier sent with every authorization.
pub(crate) const RAIL: &str = "googlepay";

/// Currencies the connector advertises.
pub(crate) const CURRENCIES: &[&str] = &[
    "USD", "EUR", "GBP", "CAD", "AUD", "CHF", "SEK", "NOK", "DKK", "JPY", "SGD", "HKD", "NZD",
];

/// Countries with standard wallet gateway availability.
pub(crate) const COUNTRIES: &[&str] = &[
    "US", "GB", "DE", "FR", "NL", "IE", "ES", "IT", "CA", "AU", "NZ", "SG", "HK", "JP",
];

/// Google Pay connector over the provider-neutral [`Connector`] surface.
///
/// The connector forwards an already validated wallet token to the configured gateway. The
/// secret key is never serialized or logged; [`std::fmt::Debug`] redacts it. Every request
/// carries the caller's idempotency key and a bearer authorization header.
pub struct GooglePayConnector {
    manifest: ConnectorManifest,
    merchant_id: String,
    secret_key: String,
    base_url: String,
    transport: Arc<dyn HttpTransport>,
}

impl GooglePayConnector {
    /// Provider base URL without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Assembles a validated connector from its builder inputs.
    pub(crate) fn assemble(
        manifest: ConnectorManifest,
        merchant_id: String,
        secret_key: String,
        base_url: String,
        transport: Arc<dyn HttpTransport>,
    ) -> Self {
        Self {
            manifest,
            merchant_id,
            secret_key,
            base_url,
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
            return Err(GooglePayError::from_response(status, &body));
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

    fn require_amount(&self, request: &ConnectorRequest) -> Result<(), ConnectorError> {
        if request.amount_minor <= 0 {
            return Err(ConnectorError::invalid_request(
                "amount must be greater than zero",
            ));
        }
        Ok(())
    }

    fn payment_path(reference: &str, action: &str) -> String {
        format!("/v1/payments/{reference}/{action}")
    }

    fn payment_body(&self, request: &ConnectorRequest) -> Value {
        json!({
            "merchant_id": self.merchant_id,
            "rail": RAIL,
            "token": request.payment_method_token,
            "amount_minor": request.amount_minor,
            "currency": request.currency,
            "idempotency_key": request.idempotency_key,
            "metadata": request.metadata,
        })
    }
}

#[async_trait]
impl Connector for GooglePayConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.require_amount(request)?;
        self.post("/v1/payments", request, self.payment_body(request))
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
            &Self::payment_path(&request.payment_method_token, "capture"),
            request,
            json!({}),
        )
        .await
    }

    async fn void(&self, request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        request.validate()?;
        self.post(
            &Self::payment_path(&request.payment_method_token, "cancel"),
            request,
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
        self.post(
            &Self::payment_path(&request.payment_method_token, "refunds"),
            request,
            json!({}),
        )
        .await
    }
}

impl std::fmt::Debug for GooglePayConnector {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GooglePayConnector")
            .field("manifest", &self.manifest)
            .field("merchant_id", &self.merchant_id)
            .field("secret_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

/// Google Pay provider descriptor.
#[derive(Debug, Default, Clone, Copy)]
pub struct GooglePay;

impl GooglePay {
    fn from_credentials(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<GooglePayConnector, ConnectorError> {
        let manifest = Self::manifest(credentials)?;
        let base_url = match credentials.text("base_url") {
            "" => DEFAULT_GOOGLEPAY_BASE_URL.to_owned(),
            value => value.to_owned(),
        };
        let merchant_id = credentials.required("merchant_id")?.to_owned();
        let secret_key = credentials.required("secret_key")?.to_owned();
        Ok(GooglePayConnector::assemble(
            manifest,
            merchant_id,
            secret_key,
            base_url,
            transport,
        ))
    }
}

impl Provider for GooglePay {
    const ID: &'static str = "googlepay";
    const DISPLAY_NAME: &'static str = "Google Pay";
    const OPERATIONS: &'static [Operation] = &[
        Operation::Authorize,
        Operation::Capture,
        Operation::Void,
        Operation::Refund,
    ];
    const CURRENCIES: &'static [&'static str] = CURRENCIES;
    const COUNTRIES: &'static [&'static str] = COUNTRIES;
    const CREDENTIALS: &'static [CredentialField] = &[
        CredentialField::plain("merchant_id", &["GOOGLEPAY_MERCHANT_ID"]).required(),
        CredentialField::secret("secret_key", &["GOOGLEPAY_SECRET_KEY"]),
        CredentialField::url("base_url", &["GOOGLEPAY_BASE_URL"])
            .default(DEFAULT_GOOGLEPAY_BASE_URL),
        CredentialField::flag("sandbox", &["GOOGLEPAY_SANDBOX"]),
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

    use super::{DEFAULT_GOOGLEPAY_BASE_URL, GooglePay, GooglePayConnector};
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

    const MERCHANT: &str = "merchant.test.googlepay";
    const SECRET: &str = "googlepay-secret-key";

    fn credentials() -> Credentials {
        let mut credentials = Credentials::new();
        credentials.insert("merchant_id", MERCHANT, false);
        credentials.insert("secret_key", SECRET, true);
        credentials.insert("base_url", "https://wallet.test/googlepay", false);
        credentials.insert("sandbox", "true", false);
        credentials
    }

    fn connector(transport: Arc<FakeTransport>) -> GooglePayConnector {
        GooglePay::from_credentials(&credentials(), transport).expect("connector")
    }

    fn request() -> ConnectorRequest {
        ConnectorRequest::new("idem-1", 1_000, "USD", "googlepay-wallet-token")
            .with_metadata(json!({"order": "42"}))
    }

    fn success() -> (u16, Value) {
        (200, json!({"id": "pay_123", "status": "succeeded"}))
    }

    #[test]
    fn default_base_url_points_at_the_wallet_gateway() {
        assert_eq!(
            DEFAULT_GOOGLEPAY_BASE_URL,
            "https://wallet-gateway.local/googlepay"
        );
    }

    #[test]
    fn manifest_advertises_payment_operations_without_payout() {
        let transport = Arc::new(FakeTransport::new(200, json!({})));
        let connector = connector(transport);
        let manifest = connector.manifest();

        assert_eq!(manifest.id(), "googlepay");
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
    async fn authorize_posts_the_wallet_payment_shape() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        let response = connector.authorize(&request()).await.expect("authorize");
        assert_eq!(response.provider_reference, "pay_123");
        assert_eq!(response.status, "succeeded");

        let call = transport.last();
        assert_eq!(call.url, "https://wallet.test/googlepay/v1/payments");
        assert_eq!(call.body["merchant_id"], MERCHANT);
        assert_eq!(call.body["rail"], "googlepay");
        assert_eq!(call.body["token"], "googlepay-wallet-token");
        assert_eq!(call.body["amount_minor"], 1_000);
        assert_eq!(call.body["currency"], "USD");
        assert_eq!(call.body["idempotency_key"], "idem-1");
        assert_eq!(call.body["metadata"]["order"], "42");
    }

    #[tokio::test]
    async fn authorize_sends_bearer_and_idempotency_headers() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));

        connector.authorize(&request()).await.expect("authorize");
        let call = transport.last();
        assert!(
            call.headers
                .contains(&("Authorization".to_owned(), format!("Bearer {SECRET}")))
        );
        assert!(
            call.headers
                .contains(&("Idempotency-Key".to_owned(), "idem-1".to_owned()))
        );
        assert!(
            call.headers
                .contains(&("Content-Type".to_owned(), "application/json".to_owned()))
        );
    }

    #[tokio::test]
    async fn capture_uses_the_reference_capture_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-2", 500, "USD", "pay_123");

        connector.capture(&request).await.expect("capture");
        let call = transport.last();
        assert_eq!(
            call.url,
            "https://wallet.test/googlepay/v1/payments/pay_123/capture"
        );
        assert_eq!(call.body, json!({}));
    }

    #[tokio::test]
    async fn void_uses_the_cancel_path() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-3", 0, "USD", "pay_123");

        connector.void(&request).await.expect("void");
        assert_eq!(
            transport.last().url,
            "https://wallet.test/googlepay/v1/payments/pay_123/cancel"
        );
    }

    #[tokio::test]
    async fn refund_uses_the_refunds_path() {
        let transport = Arc::new(FakeTransport::new(
            200,
            json!({"id": "ref_123", "status": "succeeded"}),
        ));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-4", 250, "USD", "pay_123");

        let response = connector.refund(&request).await.expect("refund");
        assert_eq!(response.provider_reference, "ref_123");
        assert_eq!(
            transport.last().url,
            "https://wallet.test/googlepay/v1/payments/pay_123/refunds"
        );
    }

    #[tokio::test]
    async fn maps_top_level_wallet_error_fields() {
        let transport = Arc::new(FakeTransport::new(
            402,
            json!({"code": "payment_declined", "message": "Payment was declined."}),
        ));
        let connector = connector(transport);

        let error = connector.authorize(&request()).await.expect_err("declined");
        assert_eq!(error.code(), "payment_declined");
        assert_eq!(error.message(), "Payment was declined.");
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
        let request = ConnectorRequest::new("", 1_000, "USD", "googlepay-wallet-token");

        let error = connector.authorize(&request).await.expect_err("invalid");
        assert_eq!(error.code(), "invalid_request");
        assert_eq!(transport.count(), 0);
    }

    #[tokio::test]
    async fn rejects_non_positive_amount() {
        let transport = Arc::new(FakeTransport::new(200, success().1));
        let connector = connector(Arc::clone(&transport));
        let request = ConnectorRequest::new("idem-5", 0, "USD", "googlepay-wallet-token");

        let error = connector.authorize(&request).await.expect_err("amount");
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
        assert!(!rendered.contains(SECRET));
        assert!(rendered.contains("<redacted>"));
    }
}
