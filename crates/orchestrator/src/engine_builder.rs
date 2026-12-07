use std::sync::Arc;

use errors::AppError;
use outbox::OutboxStore;

use crate::{ControlTokenVerifier, Engine, TaskStore, WorkflowStore};

/// Builder for [`Engine`].
pub struct EngineBuilder {
    tasks: Arc<dyn TaskStore>,
    workflows: Arc<dyn WorkflowStore>,
    verifier: ControlTokenVerifier,
    outbox: Option<Arc<dyn OutboxStore>>,
}

impl EngineBuilder {
    /// Creates a builder from the two stores and the control token verifier.
    #[must_use]
    pub fn new(
        tasks: Arc<dyn TaskStore>,
        workflows: Arc<dyn WorkflowStore>,
        verifier: ControlTokenVerifier,
    ) -> Self {
        Self {
            tasks,
            workflows,
            verifier,
            outbox: None,
        }
    }

    /// Wires the outbox used by EVENT nodes.
    #[must_use]
    pub fn outbox(mut self, outbox: Arc<dyn OutboxStore>) -> Self {
        self.outbox = Some(outbox);
        self
    }

    /// Builds the engine.
    pub fn build(self) -> Result<Engine, AppError> {
        Ok(Engine {
            tasks: self.tasks,
            workflows: self.workflows,
            verifier: self.verifier,
            outbox: self.outbox,
        })
    }
}
