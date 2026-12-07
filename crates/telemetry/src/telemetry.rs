/// Bootstraps service metadata. OTLP export is added behind a feature once the collector is wired.
#[derive(Debug, Default, Clone, Copy)]
pub struct Telemetry;

impl Telemetry {
    /// Records the service identity on the tracing span field set.
    pub fn init(&self, service_name: &str) {
        tracing::info!(service = service_name, "telemetry initialised");
    }
}
