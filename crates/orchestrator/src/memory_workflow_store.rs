use std::collections::HashMap;
use std::sync::Mutex;

use contracts::WorkflowDefinition;
use errors::AppError;

use crate::{ExecutionRecord, ExecutionStatus, NewExecution, WorkflowStore};

/// Reference workflow store kept in memory.
///
/// Used by the engine tests. Definitions can be inserted up front and executions are created
/// with time-ordered ids.
#[derive(Debug, Default)]
pub struct InMemoryWorkflowStore {
    definitions: Mutex<Vec<WorkflowDefinition>>,
    executions: Mutex<HashMap<String, ExecutionRecord>>,
}

impl InMemoryWorkflowStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Publishes a definition.
    pub fn insert_definition(&self, definition: WorkflowDefinition) {
        let Ok(mut definitions) = self.definitions.lock() else {
            return;
        };
        definitions.push(definition);
    }

    fn definitions(&self) -> Result<std::sync::MutexGuard<'_, Vec<WorkflowDefinition>>, AppError> {
        self.definitions
            .lock()
            .map_err(|_| AppError::internal("workflow definition lock poisoned"))
    }

    fn executions(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, HashMap<String, ExecutionRecord>>, AppError> {
        self.executions
            .lock()
            .map_err(|_| AppError::internal("execution lock poisoned"))
    }
}

#[async_trait::async_trait]
impl WorkflowStore for InMemoryWorkflowStore {
    async fn definition(
        &self,
        name: &str,
        version: u32,
    ) -> Result<Option<WorkflowDefinition>, AppError> {
        let definitions = self.definitions()?;
        let candidates = definitions
            .iter()
            .filter(|definition| definition.name == name);
        let found = if version == 0 {
            candidates.max_by_key(|definition| definition.version)
        } else {
            candidates
                .filter(|definition| definition.version == version)
                .max_by_key(|definition| definition.version)
        };
        Ok(found.cloned())
    }

    async fn create_execution(&self, execution: &NewExecution) -> Result<String, AppError> {
        let id = uuid::Uuid::now_v7().to_string();
        let record = ExecutionRecord::new(
            &id,
            execution.name(),
            execution.version(),
            execution.input_ciphertext(),
            execution.input_key_id(),
            execution.recipient_key_id(),
        );
        self.executions()?.insert(id.clone(), record);
        Ok(id)
    }

    async fn set_execution_status(
        &self,
        execution_id: &str,
        status: ExecutionStatus,
    ) -> Result<(), AppError> {
        let mut executions = self.executions()?;
        let record = executions
            .get_mut(execution_id)
            .ok_or_else(|| AppError::not_found(format!("execution not found: {execution_id}")))?;
        record.set_status(status);
        Ok(())
    }

    async fn execution(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, AppError> {
        Ok(self.executions()?.get(execution_id).cloned())
    }

    async fn set_child_execution(
        &self,
        execution_id: &str,
        child_execution_id: &str,
    ) -> Result<(), AppError> {
        let mut executions = self.executions()?;
        let record = executions
            .get_mut(execution_id)
            .ok_or_else(|| AppError::not_found(format!("execution not found: {execution_id}")))?;
        record.set_child_execution(child_execution_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use contracts::{NodeDefinition, NodeKind, WorkflowDefinition};

    use super::InMemoryWorkflowStore;
    use crate::{ExecutionStatus, NewExecution, WorkflowStore};

    fn definition(version: u32) -> WorkflowDefinition {
        WorkflowDefinition {
            name: "ingest".to_owned(),
            version,
            nodes: vec![NodeDefinition {
                id: "start".to_owned(),
                kind: NodeKind::Task,
                task_type: "resize".to_owned(),
                recipient_key_id: "key".to_owned(),
                result_key_id: String::new(),
                branches: Vec::new(),
                join_policy: contracts::JoinPolicy::All,
                max_attempts: 1,
                timeout_ms: 0,
                max_iterations: 1,
            }],
            edges: Vec::new(),
        }
    }

    #[tokio::test]
    async fn version_zero_selects_latest() {
        let store = InMemoryWorkflowStore::new();
        store.insert_definition(definition(1));
        store.insert_definition(definition(3));

        let latest = store
            .definition("ingest", 0)
            .await
            .expect("lookup")
            .expect("definition exists");
        assert_eq!(latest.version, 3);
    }

    #[tokio::test]
    async fn execution_moves_through_statuses() {
        let store = InMemoryWorkflowStore::new();
        store.insert_definition(definition(1));
        let request = NewExecution::builder()
            .name("ingest")
            .version(1)
            .input_ciphertext("cipher")
            .input_key_id("key-1")
            .recipient_key_id("key-2")
            .build()
            .expect("execution builds");

        let id = store.create_execution(&request).await.expect("create");
        store
            .set_execution_status(&id, ExecutionStatus::Completed)
            .await
            .expect("status");

        let record = store
            .execution(&id)
            .await
            .expect("lookup")
            .expect("execution exists");
        assert_eq!(record.status(), ExecutionStatus::Completed);
    }

    #[tokio::test]
    async fn unknown_execution_status_update_fails() {
        let store = InMemoryWorkflowStore::new();
        assert!(
            store
                .set_execution_status("missing", ExecutionStatus::Failed)
                .await
                .is_err()
        );
    }
}
