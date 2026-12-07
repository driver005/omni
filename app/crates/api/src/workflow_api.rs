use std::sync::Arc;

use contracts::WorkflowDefinition;
use database::WorkflowStore;
use entities::WorkflowExecution;
use errors::AppError;

/// Request to start an execution of a stored workflow.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StartExecution {
    pub workflow_id: String,
    pub input_ciphertext: String,
    pub input_key_id: String,
}

/// Workflow definition and execution surface.
pub struct WorkflowApi {
    workflows: Arc<dyn WorkflowStore>,
}

impl WorkflowApi {
    /// Builds the surface over a workflow store.
    #[must_use]
    pub fn new(workflows: Arc<dyn WorkflowStore>) -> Self {
        Self { workflows }
    }

    /// Validates and upserts a definition, returning its id.
    pub async fn upsert(&self, definition: WorkflowDefinition) -> Result<String, AppError> {
        self.validate(&definition)?;
        self.workflows.upsert_definition(&definition).await
    }

    /// Loads a definition by name and version.
    pub async fn get(&self, name: &str, version: u32) -> Result<WorkflowDefinition, AppError> {
        self.workflows.get_definition(name, version).await
    }

    /// Starts an execution with sealed input.
    pub async fn start(&self, request: StartExecution) -> Result<WorkflowExecution, AppError> {
        if request.workflow_id.trim().is_empty() {
            return Err(AppError::bad_request("workflow_id is required"));
        }
        if request.input_ciphertext.is_empty() || request.input_key_id.is_empty() {
            return Err(AppError::bad_request(
                "input_ciphertext and input_key_id are required",
            ));
        }
        self.workflows
            .create_execution(
                &request.workflow_id,
                &request.input_ciphertext,
                &request.input_key_id,
            )
            .await
    }

    /// Loads one execution.
    pub async fn execution(&self, execution_id: &str) -> Result<WorkflowExecution, AppError> {
        self.workflows.get_execution(execution_id).await
    }

    fn validate(&self, definition: &WorkflowDefinition) -> Result<(), AppError> {
        if definition.name.trim().is_empty() {
            return Err(AppError::bad_request("workflow name is required"));
        }
        if definition.nodes.is_empty() {
            return Err(AppError::bad_request(
                "workflow must have at least one node",
            ));
        }
        if definition.nodes.len() > 1024 || definition.edges.len() > 8192 {
            return Err(AppError::bad_request("workflow definition exceeds limits"));
        }
        let mut seen = std::collections::BTreeSet::new();
        for node in &definition.nodes {
            if node.id.trim().is_empty() {
                return Err(AppError::bad_request("node id is required"));
            }
            if !seen.insert(node.id.as_str()) {
                return Err(AppError::bad_request(format!(
                    "duplicate node id: {}",
                    node.id
                )));
            }
        }
        for edge in &definition.edges {
            if !seen.contains(edge.from.as_str()) || !seen.contains(edge.to.as_str()) {
                return Err(AppError::bad_request("edge references an unknown node"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::WorkflowApi;
    use contracts::{NodeDefinition, NodeKind, WorkflowDefinition, WorkflowEdge};
    use std::sync::Arc;

    struct NullWorkflows;

    #[async_trait::async_trait]
    impl database::WorkflowStore for NullWorkflows {
        async fn upsert_definition(
            &self,
            _definition: &WorkflowDefinition,
        ) -> Result<String, errors::AppError> {
            Ok("wf1".to_owned())
        }

        async fn get_definition(
            &self,
            _name: &str,
            _version: u32,
        ) -> Result<WorkflowDefinition, errors::AppError> {
            Err(errors::AppError::not_found("missing"))
        }

        async fn create_execution(
            &self,
            _workflow_id: &str,
            _input_ciphertext: &str,
            _input_key_id: &str,
        ) -> Result<entities::WorkflowExecution, errors::AppError> {
            Err(errors::AppError::not_found("missing"))
        }

        async fn set_execution_status(
            &self,
            _execution_id: &str,
            _status: &str,
        ) -> Result<(), errors::AppError> {
            Ok(())
        }

        async fn get_execution(
            &self,
            _execution_id: &str,
        ) -> Result<entities::WorkflowExecution, errors::AppError> {
            Err(errors::AppError::not_found("missing"))
        }
    }

    fn definition() -> WorkflowDefinition {
        WorkflowDefinition {
            name: "demo".to_owned(),
            version: 1,
            nodes: vec![
                NodeDefinition {
                    id: "a".to_owned(),
                    kind: NodeKind::Task,
                    task_type: "echo".to_owned(),
                    recipient_key_id: "k1".to_owned(),
                    result_key_id: String::new(),
                    branches: Vec::new(),
                    join_policy: contracts::JoinPolicy::All,
                    max_attempts: 3,
                    timeout_ms: 0,
                    max_iterations: 1,
                },
                NodeDefinition {
                    id: "b".to_owned(),
                    kind: NodeKind::Terminate,
                    task_type: String::new(),
                    recipient_key_id: String::new(),
                    result_key_id: String::new(),
                    branches: Vec::new(),
                    join_policy: contracts::JoinPolicy::All,
                    max_attempts: 0,
                    timeout_ms: 0,
                    max_iterations: 1,
                },
            ],
            edges: vec![WorkflowEdge {
                from: "a".to_owned(),
                to: "b".to_owned(),
                branch_index: None,
            }],
        }
    }

    #[tokio::test]
    async fn rejects_duplicate_node_ids() {
        let api = WorkflowApi::new(Arc::new(NullWorkflows));
        let mut flow = definition();
        flow.nodes[1].id = "a".to_owned();
        assert!(api.upsert(flow).await.is_err());
    }

    #[tokio::test]
    async fn rejects_dangling_edge() {
        let api = WorkflowApi::new(Arc::new(NullWorkflows));
        let mut flow = definition();
        flow.edges[0].to = "ghost".to_owned();
        assert!(api.upsert(flow).await.is_err());
    }
}
