//! Builder for [`WorkflowSpec`](crate::WorkflowSpec).

use crate::workflow_spec::WorkflowSpec;

/// Fluent builder with demo-compatible defaults.
#[derive(Debug, Clone)]
pub struct WorkflowSpecBuilder {
    workflow_name: String,
    client_key_id: String,
    worker_key_id: String,
    task_type: String,
}

impl Default for WorkflowSpecBuilder {
    fn default() -> Self {
        Self {
            workflow_name: "demo".to_owned(),
            client_key_id: "client-1".to_owned(),
            worker_key_id: "worker-1".to_owned(),
            task_type: "echo".to_owned(),
        }
    }
}

impl WorkflowSpecBuilder {
    /// Creates a builder with the demo defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the workflow name written into the definition.
    #[must_use]
    pub fn workflow_name(mut self, workflow_name: impl Into<String>) -> Self {
        self.workflow_name = workflow_name.into();
        self
    }

    /// Sets the recipient key written into the task node.
    #[must_use]
    pub fn client_key_id(mut self, client_key_id: impl Into<String>) -> Self {
        self.client_key_id = client_key_id.into();
        self
    }

    /// Sets the worker key the task is encrypted to.
    #[must_use]
    pub fn worker_key_id(mut self, worker_key_id: impl Into<String>) -> Self {
        self.worker_key_id = worker_key_id.into();
        self
    }

    /// Sets the task type the executable node declares.
    #[must_use]
    pub fn task_type(mut self, task_type: impl Into<String>) -> Self {
        self.task_type = task_type.into();
        self
    }

    /// Builds the configured spec.
    #[must_use]
    pub fn build(self) -> WorkflowSpec {
        WorkflowSpec::from_parts(
            self.workflow_name,
            self.client_key_id,
            self.worker_key_id,
            self.task_type,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::WorkflowSpecBuilder;

    #[test]
    fn defaults_build_the_demo_spec() {
        let spec = WorkflowSpecBuilder::new().build();
        assert_eq!(spec.workflow_name(), "demo");
        assert_eq!(spec.client_key_id(), "client-1");
    }
}
