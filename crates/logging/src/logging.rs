use tracing_subscriber::EnvFilter;

/// Installs the process-wide tracing subscriber.
#[derive(Debug, Default, Clone, Copy)]
pub struct Logging;

impl Logging {
    /// Installs a human-readable subscriber, honouring `RUST_LOG` with `default_level` as fallback.
    pub fn init(&self, default_level: &str) {
        let filter =
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level));
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(true)
            .try_init();
    }

    /// Installs a JSON subscriber, suited to container logs.
    pub fn init_json(&self, default_level: &str) {
        let filter =
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level));
        let _ = tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .with_target(true)
            .try_init();
    }
}
