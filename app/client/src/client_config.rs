//! Client configuration loaded from the process environment.

use settings::{ConfigSource, EnvBindings};

/// Connection and workflow settings for the demo client.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    engine_url: String,
    api_token: String,
    client_key_id: String,
    worker_key_id: String,
    task_type: String,
    workflow_name: String,
    marker: String,
    timeout_secs: u64,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            engine_url: "http://127.0.0.1:8080".to_owned(),
            api_token: String::new(),
            client_key_id: "client-1".to_owned(),
            worker_key_id: "worker-1".to_owned(),
            task_type: "echo".to_owned(),
            workflow_name: "demo".to_owned(),
            marker: "PLAINTEXT_MARKER_DO_NOT_LEAK".to_owned(),
            timeout_secs: 30,
        }
    }
}

impl ClientConfig {
    const ENV_BINDINGS: EnvBindings = &[
        ("engine_url", "APP_ENGINE_URL"),
        ("api_token", "APP_API_TOKEN"),
        ("client_key_id", "APP_CLIENT_KEY_ID"),
        ("worker_key_id", "APP_WORKER_KEY_ID"),
        ("task_type", "APP_TASK_TYPE"),
        ("workflow_name", "APP_WORKFLOW_NAME"),
    ];

    /// Builds the default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads `APP_ENGINE_URL`, `APP_API_TOKEN`, `APP_CLIENT_KEY_ID`, and
    /// `APP_WORKFLOW_NAME`, keeping defaults for unset variables.
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_source(&ConfigSource::from_layers_lenient(
            "client",
            Self::ENV_BINDINGS,
        ))
    }

    fn from_source(source: &ConfigSource) -> Self {
        let defaults = Self::default();
        Self {
            engine_url: source.text("engine_url", &defaults.engine_url),
            api_token: source.text("api_token", &defaults.api_token),
            client_key_id: source.text("client_key_id", &defaults.client_key_id),
            worker_key_id: source.text("worker_key_id", &defaults.worker_key_id),
            task_type: source.text("task_type", &defaults.task_type),
            workflow_name: source.text("workflow_name", &defaults.workflow_name),
            ..defaults
        }
    }

    /// Sets the control-plane base URL.
    #[must_use]
    pub fn with_engine_url(mut self, engine_url: impl Into<String>) -> Self {
        self.engine_url = engine_url.into();
        self
    }

    /// Sets the worker key id task inputs are encrypted to.
    #[must_use]
    pub fn with_worker_key_id(mut self, worker_key_id: impl Into<String>) -> Self {
        self.worker_key_id = worker_key_id.into();
        self
    }

    /// Sets the bearer token sent with control-plane requests.
    #[must_use]
    pub fn with_api_token(mut self, api_token: impl Into<String>) -> Self {
        self.api_token = api_token.into();
        self
    }

    /// Sets the client signing key identifier used in routing metadata.
    #[must_use]
    pub fn with_client_key_id(mut self, client_key_id: impl Into<String>) -> Self {
        self.client_key_id = client_key_id.into();
        self
    }

    /// Sets the workflow name registered and started by the client.
    #[must_use]
    pub fn with_workflow_name(mut self, workflow_name: impl Into<String>) -> Self {
        self.workflow_name = workflow_name.into();
        self
    }

    /// Sets the plaintext marker submitted as the input ciphertext.
    #[must_use]
    pub fn with_marker(mut self, marker: impl Into<String>) -> Self {
        self.marker = marker.into();
        self
    }

    /// Sets the overall completion timeout in seconds.
    #[must_use]
    pub fn with_timeout_secs(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = timeout_secs;
        self
    }

    /// Control-plane base URL.
    #[must_use]
    pub fn engine_url(&self) -> &str {
        &self.engine_url
    }

    /// Bearer token for control-plane requests.
    #[must_use]
    pub fn api_token(&self) -> &str {
        &self.api_token
    }

    /// Identifier used as the client key and routing recipient.
    #[must_use]
    pub fn worker_key_id(&self) -> &str {
        &self.worker_key_id
    }

    /// Task type the executable node declares.
    #[must_use]
    pub fn task_type(&self) -> &str {
        &self.task_type
    }

    pub fn client_key_id(&self) -> &str {
        &self.client_key_id
    }

    /// Workflow name used when registering and starting the definition.
    #[must_use]
    pub fn workflow_name(&self) -> &str {
        &self.workflow_name
    }

    /// Plaintext marker the client supplies as the input ciphertext.
    #[must_use]
    pub fn marker(&self) -> &str {
        &self.marker
    }

    /// Overall completion timeout in seconds.
    #[must_use]
    pub fn timeout_secs(&self) -> u64 {
        self.timeout_secs
    }
}

#[cfg(test)]
mod tests {
    use figment::Figment;
    use figment::providers::Serialized;
    use settings::ConfigSource;

    use super::ClientConfig;

    #[test]
    fn defaults_match_the_demo_contract() {
        let config = ClientConfig::default();
        assert_eq!(config.engine_url(), "http://127.0.0.1:8080");
        assert_eq!(config.api_token(), "");
        assert_eq!(config.client_key_id(), "client-1");
        assert_eq!(config.workflow_name(), "demo");
        assert_eq!(config.marker(), "PLAINTEXT_MARKER_DO_NOT_LEAK");
        assert_eq!(config.timeout_secs(), 30);
    }

    #[test]
    fn setters_override_defaults() {
        let config = ClientConfig::new()
            .with_engine_url("http://engine:9000")
            .with_api_token("token")
            .with_client_key_id("client-9")
            .with_workflow_name("other")
            .with_marker("MARKER")
            .with_timeout_secs(5);
        assert_eq!(config.engine_url(), "http://engine:9000");
        assert_eq!(config.api_token(), "token");
        assert_eq!(config.client_key_id(), "client-9");
        assert_eq!(config.workflow_name(), "other");
        assert_eq!(config.marker(), "MARKER");
        assert_eq!(config.timeout_secs(), 5);
    }

    #[test]
    fn env_overrides_file_and_defaults() {
        let file = Figment::new().merge(Serialized::default("engine_url", "http://file:7000"));
        let environment = file.merge(Serialized::default("engine_url", "http://env:9000"));
        let config = ClientConfig::from_source(&ConfigSource::from_figment(environment));
        assert_eq!(config.engine_url(), "http://env:9000");
        assert_eq!(config.client_key_id(), "client-1");
        assert_eq!(config.timeout_secs(), 30);
    }
}
