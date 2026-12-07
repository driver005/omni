use async_trait::async_trait;
use contracts::WorkflowDefinition;
use entities::WorkflowExecution;
use errors::AppError;

/// Definition and execution port for workflows.
#[async_trait]
pub trait WorkflowStore: Send + Sync {
    /// Inserts or replaces `(name, version)` and returns the workflow id.
    async fn upsert_definition(&self, definition: &WorkflowDefinition) -> Result<String, AppError>;

    /// Loads the definition stored under `(name, version)`.
    async fn get_definition(
        &self,
        name: &str,
        version: u32,
    ) -> Result<WorkflowDefinition, AppError>;

    /// Starts a new execution of `workflow_id` with sealed input.
    async fn create_execution(
        &self,
        workflow_id: &str,
        input_ciphertext: &str,
        input_key_id: &str,
    ) -> Result<WorkflowExecution, AppError>;

    /// Moves an execution to `status`, stamping `finished_at` for terminal states.
    async fn set_execution_status(&self, execution_id: &str, status: &str) -> Result<(), AppError>;

    /// Loads one execution by id.
    async fn get_execution(&self, execution_id: &str) -> Result<WorkflowExecution, AppError>;
}

#[cfg(test)]
mod tests {
    use super::WorkflowStore;

    #[test]
    fn trait_is_object_safe_for_injection() {
        fn accepts(_: &dyn WorkflowStore) {}
        let _ = accepts;
    }
}
