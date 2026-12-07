use std::sync::Arc;

use durable::{HistoryStore, InMemoryHistoryStore};
use errors::AppError;
use outbox::OutboxStore;

use crate::{ControlTokenVerifier, Engine, TaskStore, WorkflowStore};

/// Builder for [`Engine`].
pub struct EngineBuilder {
    tasks: Arc<dyn TaskStore>,
    workflows: Arc<dyn WorkflowStore>,
    verifier: ControlTokenVerifier,
    outbox: Option<Arc<dyn OutboxStore>>,
    history: Arc<dyn HistoryStore>,
}

impl EngineBuilder {
    /// Creates a builder from the two stores and the control token verifier.
    ///
    /// History defaults to a private [`InMemoryHistoryStore`]; production callers wire a
    /// durable store with [`EngineBuilder::history`].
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
            history: Arc::new(InMemoryHistoryStore::new()),
        }
    }

    /// Wires the outbox used by EVENT nodes.
    #[must_use]
    pub fn outbox(mut self, outbox: Arc<dyn OutboxStore>) -> Self {
        self.outbox = Some(outbox);
        self
    }

    /// Wires the durable history store.
    #[must_use]
    pub fn history(mut self, history: Arc<dyn HistoryStore>) -> Self {
        self.history = history;
        self
    }

    /// Builds the engine.
    pub fn build(self) -> Result<Engine, AppError> {
        Ok(Engine {
            tasks: self.tasks,
            workflows: self.workflows,
            verifier: self.verifier,
            outbox: self.outbox,
            history: self.history,
        })
    }
}
