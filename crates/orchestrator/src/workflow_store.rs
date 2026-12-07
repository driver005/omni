use contracts::WorkflowDefinition;
use errors::AppError;

use crate::{ExecutionRecord, ExecutionStatus, NewExecution};

/// Storage port for workflow definitions and executions.
///
/// Definitions contain routing metadata only: node kinds, edges, join policies. No payload
/// ever reaches this trait.
#[async_trait::async_trait]
pub trait WorkflowStore: Send + Sync {
    /// Loads a definition. `version == 0` selects the latest published version.
    async fn definition(
        &self,
        name: &str,
        version: u32,
    ) -> Result<Option<WorkflowDefinition>, AppError>;

    /// Creates a running execution and returns its id.
    async fn create_execution(&self, execution: &NewExecution) -> Result<String, AppError>;

    /// Sets the execution status.
    async fn set_execution_status(
        &self,
        execution_id: &str,
        status: ExecutionStatus,
    ) -> Result<(), AppError>;

    /// Loads one execution.
    async fn execution(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, AppError>;

    /// Records the child execution spawned by a SUB_WORKFLOW node.
    async fn set_child_execution(
        &self,
        execution_id: &str,
        child_execution_id: &str,
    ) -> Result<(), AppError>;
}
