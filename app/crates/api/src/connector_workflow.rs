use contracts::{JoinPolicy, NodeDefinition, NodeKind, WorkflowDefinition, WorkflowEdge};

/// Builds single-connector workflow definitions (capture, refund, void).
#[derive(Debug, Clone, Copy)]
pub struct ConnectorWorkflow;

impl ConnectorWorkflow {
    /// Returns a `task -> terminate` definition for one connector operation.
    #[must_use]
    pub fn definition(name: &str, task_type: &str, result_key_id: &str) -> WorkflowDefinition {
        let task = NodeDefinition {
            id: "connector".to_owned(),
            kind: NodeKind::Task,
            task_type: task_type.to_owned(),
            recipient_key_id: String::new(),
            result_key_id: result_key_id.to_owned(),
            branches: Vec::new(),
            join_policy: JoinPolicy::All,
            max_attempts: 1,
            timeout_ms: 60_000,
            max_iterations: 1,
        };
        let done = NodeDefinition {
            id: "done".to_owned(),
            kind: NodeKind::Terminate,
            task_type: String::new(),
            recipient_key_id: String::new(),
            result_key_id: String::new(),
            branches: Vec::new(),
            join_policy: JoinPolicy::All,
            max_attempts: 0,
            timeout_ms: 0,
            max_iterations: 1,
        };
        WorkflowDefinition {
            name: name.to_owned(),
            version: 1,
            nodes: vec![task, done],
            edges: vec![WorkflowEdge {
                from: "connector".to_owned(),
                to: "done".to_owned(),
                branch_index: None,
            }],
        }
    }
}
