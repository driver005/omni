use settings::{ConfigSource, EnvBindings};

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
    const ENV_BINDINGS: EnvBindings = &[
        ("engine_url", "APP_ENGINE_URL"),
        ("client_key_id", "APP_CLIENT_KEY_ID"),
        ("router_key_id", "APP_ROUTER_KEY_ID"),
        ("connector_id", "APP_CONNECTOR_ID"),
        ("connector_key_id", "APP_CONNECTOR_KEY_ID"),
        ("workflow_name", "APP_PAYMENT_WORKFLOW"),
        ("amount_minor", "APP_AMOUNT_MINOR"),
        ("currency", "APP_CURRENCY"),
        ("merchant_id", "APP_MERCHANT_ID"),
        ("operation", "APP_OPERATION"),
    ];

    /// Reads the demo configuration from the environment.
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_source(&ConfigSource::from_layers_lenient(
            "payment_client",
            Self::ENV_BINDINGS,
        ))
    }

    fn from_source(source: &ConfigSource) -> Self {
        let defaults = Self::default();
        Self {
            engine_url: source.text("engine_url", &defaults.engine_url),
            client_key_id: source.text("client_key_id", &defaults.client_key_id),
            router_key_id: source.text("router_key_id", &defaults.router_key_id),
            connector_id: source.text("connector_id", &defaults.connector_id),
            connector_key_id: source.text("connector_key_id", &defaults.connector_key_id),
            workflow_name: source.text("workflow_name", &defaults.workflow_name),
            amount_minor: source.value("amount_minor", defaults.amount_minor),
            currency: source.text("currency", &defaults.currency),
            merchant_id: source.optional_text("merchant_id"),
            operation: source.text("operation", &defaults.operation),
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

#[cfg(test)]
mod tests {
    use figment::Figment;
    use figment::providers::Serialized;
    use settings::ConfigSource;

    use super::PaymentConfig;

    #[test]
    fn defaults_match_the_demo_contract() {
        let config = PaymentConfig::default();
        assert_eq!(config.engine_url(), "http://127.0.0.1:8080");
        assert_eq!(config.connector_id(), "stripe");
        assert_eq!(config.amount_minor(), 1999);
        assert_eq!(config.currency(), "USD");
        assert_eq!(config.merchant_id(), None);
        assert_eq!(config.operation(), "capture");
    }

    #[test]
    fn env_overrides_file_and_defaults() {
        let file = Figment::new()
            .merge(Serialized::default("currency", "EUR"))
            .merge(Serialized::default("amount_minor", 500_i64));
        let environment = file
            .merge(Serialized::default("currency", "GBP"))
            .merge(Serialized::default("merchant_id", "merchant-9"));
        let config = PaymentConfig::from_source(&ConfigSource::from_figment(environment));
        assert_eq!(config.currency(), "GBP");
        assert_eq!(config.amount_minor(), 500);
        assert_eq!(config.merchant_id(), Some("merchant-9"));
        assert_eq!(config.operation(), "capture");
    }

    #[test]
    fn unparsable_amount_falls_back_to_the_default() {
        let environment = Figment::new().merge(Serialized::default("amount_minor", "not-a-number"));
        let config = PaymentConfig::from_source(&ConfigSource::from_figment(environment));
        assert_eq!(config.amount_minor(), 1999);
    }
}
