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
    /// Reads `APP_PAYMENT_WORKFLOW` and `APP_PAYMENT_WORKFLOW_VERSION`, falling back to
    /// [`Self::default`] for anything unset or unparsable.
    #[must_use]
    pub fn from_env() -> Self {
        let defaults = Self::default();
        let workflow_name = std::env::var("APP_PAYMENT_WORKFLOW")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(defaults.workflow_name);
        let workflow_version = std::env::var("APP_PAYMENT_WORKFLOW_VERSION")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(defaults.workflow_version);
        Self {
            workflow_name,
            workflow_version,
            idempotency_ttl_seconds: defaults.idempotency_ttl_seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PaymentApiConfig;

    #[test]
    fn default_targets_the_card_workflow() {
        let config = PaymentApiConfig::default();
        assert_eq!(config.workflow_name, "payment-card");
        assert_eq!(config.workflow_version, 1);
        assert_eq!(config.idempotency_ttl_seconds, 86_400);
    }
}
