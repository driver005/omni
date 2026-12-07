use settings::{ConfigSource, EnvBindings};

/// Configuration for the blind payments surface.
#[derive(Debug, Clone)]
pub struct PaymentApiConfig {
    /// Orchestrator workflow started on confirm.
    pub workflow_name: String,
    /// Version of the confirm workflow.
    pub workflow_version: u32,
    /// Lifetime of an idempotency record, in seconds.
    pub idempotency_ttl_seconds: i64,
}

impl Default for PaymentApiConfig {
    fn default() -> Self {
        Self {
            workflow_name: "payment-card".to_owned(),
            workflow_version: 1,
            idempotency_ttl_seconds: 86_400,
        }
    }
}

impl PaymentApiConfig {
    const ENV_BINDINGS: EnvBindings = &[
        ("workflow_name", "APP_PAYMENT_WORKFLOW"),
        ("workflow_version", "APP_PAYMENT_WORKFLOW_VERSION"),
    ];

    /// Reads `APP_PAYMENT_WORKFLOW` and `APP_PAYMENT_WORKFLOW_VERSION`, falling back to
    /// [`Self::default`] for anything unset or unparsable.
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_source(&ConfigSource::from_layers_lenient(
            "payments",
            Self::ENV_BINDINGS,
        ))
    }

    fn from_source(source: &ConfigSource) -> Self {
        let defaults = Self::default();
        let workflow_name = source.text("workflow_name", &defaults.workflow_name);
        let workflow_name = if workflow_name.trim().is_empty() {
            defaults.workflow_name
        } else {
            workflow_name
        };
        Self {
            workflow_name,
            workflow_version: source.value("workflow_version", defaults.workflow_version),
            idempotency_ttl_seconds: defaults.idempotency_ttl_seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use figment::Figment;
    use figment::providers::Serialized;
    use settings::ConfigSource;

    use super::PaymentApiConfig;

    #[test]
    fn default_targets_the_card_workflow() {
        let config = PaymentApiConfig::default();
        assert_eq!(config.workflow_name, "payment-card");
        assert_eq!(config.workflow_version, 1);
        assert_eq!(config.idempotency_ttl_seconds, 86_400);
    }

    #[test]
    fn env_overrides_file_and_defaults() {
        let file = Figment::new().merge(Serialized::default("workflow_name", "payment-file"));
        let environment = file
            .merge(Serialized::default("workflow_name", "payment-env"))
            .merge(Serialized::default("workflow_version", 4_u32));
        let config = PaymentApiConfig::from_source(&ConfigSource::from_figment(environment));
        assert_eq!(config.workflow_name, "payment-env");
        assert_eq!(config.workflow_version, 4);
        assert_eq!(config.idempotency_ttl_seconds, 86_400);
    }

    #[test]
    fn empty_workflow_name_falls_back_to_the_default() {
        let environment = Figment::new().merge(Serialized::default("workflow_name", "   "));
        let config = PaymentApiConfig::from_source(&ConfigSource::from_figment(environment));
        assert_eq!(config.workflow_name, "payment-card");
    }
}
