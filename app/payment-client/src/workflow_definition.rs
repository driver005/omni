use contracts::{JoinPolicy, NodeDefinition, NodeKind, WorkflowDefinition, WorkflowEdge};

/// Builds the routed payment DAG: route.decide -> <connector>.authorize -> terminate.
#[derive(Debug, Clone, Copy)]
pub struct PaymentWorkflow;

impl PaymentWorkflow {
    /// Returns the definition used by the demo client.
    #[must_use]
    pub fn definition(
        name: &str,
        router_key_id: &str,
        connector_key_id: &str,
        client_key_id: &str,
        connector_id: &str,
    ) -> WorkflowDefinition {
        let route = NodeDefinition {
            id: "route".to_owned(),
            kind: NodeKind::Switch,
            task_type: "route.decide".to_owned(),
            recipient_key_id: router_key_id.to_owned(),
            result_key_id: client_key_id.to_owned(),
            branches: Vec::new(),
            join_policy: JoinPolicy::All,
            max_attempts: 2,
            timeout_ms: 30_000,
            max_iterations: 1,
        };
        let authorize = NodeDefinition {
            id: "authorize".to_owned(),
            kind: NodeKind::Task,
            task_type: format!("{connector_id}.authorize"),
            recipient_key_id: connector_key_id.to_owned(),
            result_key_id: client_key_id.to_owned(),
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
            nodes: vec![route, authorize, done],
            edges: vec![
                WorkflowEdge {
                    from: "route".to_owned(),
                    to: "authorize".to_owned(),
                    branch_index: Some(0),
                },
                WorkflowEdge {
                    from: "authorize".to_owned(),
                    to: "done".to_owned(),
                    branch_index: None,
                },
            ],
        }
    }
}
