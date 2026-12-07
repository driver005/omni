/// Environment configuration for the payments demo client.
#[derive(Debug, Clone)]
pub struct PaymentConfig {
    engine_url: String,
    client_key_id: String,
    router_key_id: String,
    stripe_key_id: String,
    stripe_connector_id: String,
    workflow_name: String,
    timeout_secs: u64,
    amount_minor: i64,
    currency: String,
    merchant_id: Option<String>,
}

impl Default for PaymentConfig {
    fn default() -> Self {
        Self {
            engine_url: "http://127.0.0.1:8080".to_owned(),
            client_key_id: "payment-client-1".to_owned(),
            router_key_id: "routing-1".to_owned(),
            stripe_key_id: "stripe-1".to_owned(),
            stripe_connector_id: "stripe".to_owned(),
            workflow_name: "payment-card".to_owned(),
            timeout_secs: 30,
            amount_minor: 1999,
            currency: "USD".to_owned(),
            merchant_id: None,
        }
    }
}

impl PaymentConfig {
    /// Reads the demo configuration from the environment.
    #[must_use]
    pub fn from_env() -> Self {
        let defaults = Self::default();
        Self {
            engine_url: std::env::var("APP_ENGINE_URL").unwrap_or(defaults.engine_url),
            client_key_id: std::env::var("APP_CLIENT_KEY_ID").unwrap_or(defaults.client_key_id),
            router_key_id: std::env::var("APP_ROUTER_KEY_ID").unwrap_or(defaults.router_key_id),
            stripe_key_id: std::env::var("APP_STRIPE_KEY_ID").unwrap_or(defaults.stripe_key_id),
            stripe_connector_id: std::env::var("APP_STRIPE_CONNECTOR_ID")
                .unwrap_or(defaults.stripe_connector_id),
            workflow_name: std::env::var("APP_PAYMENT_WORKFLOW").unwrap_or(defaults.workflow_name),
            amount_minor: std::env::var("APP_AMOUNT_MINOR")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(defaults.amount_minor),
            currency: std::env::var("APP_CURRENCY").unwrap_or(defaults.currency),
            merchant_id: std::env::var("APP_MERCHANT_ID").ok(),
            ..defaults
        }
    }

    /// Control-plane base URL.
    #[must_use]
    pub fn engine_url(&self) -> &str {
        &self.engine_url
    }

    /// Key id published by this client.
    #[must_use]
    pub fn client_key_id(&self) -> &str {
        &self.client_key_id
    }

    /// Routing worker key id.
    #[must_use]
    pub fn router_key_id(&self) -> &str {
        &self.router_key_id
    }

    /// Stripe worker key id.
    #[must_use]
    pub fn stripe_key_id(&self) -> &str {
        &self.stripe_key_id
    }

    /// Connector id used as the envelope key and routing slot.
    #[must_use]
    pub fn stripe_connector_id(&self) -> &str {
        &self.stripe_connector_id
    }

    /// Workflow definition name.
    #[must_use]
    pub fn workflow_name(&self) -> &str {
        &self.workflow_name
    }

    /// Poll timeout.
    #[must_use]
    pub fn timeout_secs(&self) -> u64 {
        self.timeout_secs
    }

    /// Demo amount in minor units.
    #[must_use]
    pub fn amount_minor(&self) -> i64 {
        self.amount_minor
    }

    /// Merchant id; when set the client uses the payments REST API.
    #[must_use]
    pub fn merchant_id(&self) -> Option<&str> {
        self.merchant_id.as_deref()
    }

    /// Demo currency.
    #[must_use]
    pub fn currency(&self) -> &str {
        &self.currency
    }
}
