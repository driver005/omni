/// Environment configuration for the payments demo client.
#[derive(Debug, Clone)]
pub struct PaymentConfig {
    engine_url: String,
    client_key_id: String,
    router_key_id: String,
    connector_id: String,
    connector_key_id: String,
    workflow_name: String,
    timeout_secs: u64,
    amount_minor: i64,
    currency: String,
    merchant_id: Option<String>,
    operation: String,
}

impl Default for PaymentConfig {
    fn default() -> Self {
        Self {
            engine_url: "http://127.0.0.1:8080".to_owned(),
            client_key_id: "payment-client-1".to_owned(),
            router_key_id: "routing-1".to_owned(),
            connector_id: "stripe".to_owned(),
            connector_key_id: "stripe-1".to_owned(),
            workflow_name: "payment-card".to_owned(),
            timeout_secs: 30,
            amount_minor: 1999,
            currency: "USD".to_owned(),
            merchant_id: None,
            operation: "capture".to_owned(),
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
            connector_id: std::env::var("APP_CONNECTOR_ID").unwrap_or(defaults.connector_id),
            connector_key_id: std::env::var("APP_CONNECTOR_KEY_ID")
                .unwrap_or(defaults.connector_key_id),
            workflow_name: std::env::var("APP_PAYMENT_WORKFLOW").unwrap_or(defaults.workflow_name),
            amount_minor: std::env::var("APP_AMOUNT_MINOR")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(defaults.amount_minor),
            currency: std::env::var("APP_CURRENCY").unwrap_or(defaults.currency),
            merchant_id: std::env::var("APP_MERCHANT_ID").ok(),
            operation: std::env::var("APP_OPERATION").unwrap_or(defaults.operation),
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

    /// Connector id used in the envelope and task type.
    #[must_use]
    pub fn connector_id(&self) -> &str {
        &self.connector_id
    }

    /// Worker key id the connector ciphertext is sealed to.
    #[must_use]
    pub fn connector_key_id(&self) -> &str {
        &self.connector_key_id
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

    /// Settlement operation: `capture` (default) or `void`.
    #[must_use]
    pub fn operation(&self) -> &str {
        &self.operation
    }

    /// Demo currency.
    #[must_use]
    pub fn currency(&self) -> &str {
        &self.currency
    }
}
