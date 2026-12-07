//! Two-node demo workflow definition.

use contracts::{JoinPolicy, NodeDefinition, NodeKind, WorkflowDefinition, WorkflowEdge};

use crate::workflow_spec_builder::WorkflowSpecBuilder;

const TASK_NODE_ID: &str = "work";
const TERMINATE_NODE_ID: &str = "done";

/// Configured workflow name and recipient key used to build a definition.
#[derive(Debug, Clone)]
pub struct WorkflowSpec {
    workflow_name: String,
    client_key_id: String,
    worker_key_id: String,
    task_type: String,
}

impl WorkflowSpec {
    /// Starts a builder with the demo defaults.
    #[must_use]
    pub fn builder() -> WorkflowSpecBuilder {
        WorkflowSpecBuilder::new()
    }

    /// Builds the `TASK(echo) -> TERMINATE` definition at version 1.
    #[must_use]
    pub fn definition(&self) -> WorkflowDefinition {
        let task = NodeDefinition {
            id: TASK_NODE_ID.to_owned(),
            kind: NodeKind::Task,
            task_type: self.task_type.clone(),
            recipient_key_id: self.worker_key_id.clone(),
            result_key_id: self.client_key_id.clone(),
            branches: Vec::new(),
            join_policy: JoinPolicy::All,
            max_attempts: 3,
            timeout_ms: 0,
            max_iterations: 1,
        };
        let terminate = NodeDefinition {
            id: TERMINATE_NODE_ID.to_owned(),
            kind: NodeKind::Terminate,
            task_type: String::new(),
            recipient_key_id: String::new(),
            result_key_id: String::new(),
            branches: Vec::new(),
            join_policy: JoinPolicy::All,
            max_attempts: 3,
            timeout_ms: 0,
            max_iterations: 1,
        };
        let edge = WorkflowEdge {
            from: TASK_NODE_ID.to_owned(),
            to: TERMINATE_NODE_ID.to_owned(),
            branch_index: None,
        };
        WorkflowDefinition {
            name: self.workflow_name.clone(),
            version: 1,
            nodes: vec![task, terminate],
            edges: vec![edge],
        }
    }

    /// Workflow name carried by the definition.
    #[must_use]
    pub fn workflow_name(&self) -> &str {
        &self.workflow_name
    }

    /// Recipient key assigned to the executable task node.
    #[must_use]
    pub fn client_key_id(&self) -> &str {
        &self.client_key_id
    }

    /// Worker key the task is encrypted to.
    #[must_use]
    pub fn worker_key_id(&self) -> &str {
        &self.worker_key_id
    }

    /// Worker task type the executable node claims.
    #[must_use]
    pub fn task_type(&self) -> &str {
        &self.task_type
    }

    pub(crate) fn from_parts(
        workflow_name: String,
        client_key_id: String,
        worker_key_id: String,
        task_type: String,
    ) -> Self {
        Self {
            workflow_name,
            client_key_id,
            worker_key_id,
            task_type,
        }
    }
}

#[cfg(test)]
mod tests {
    use contracts::NodeKind;

    use super::WorkflowSpec;

    fn demo_spec() -> WorkflowSpec {
        WorkflowSpec::builder()
            .workflow_name("demo")
            .client_key_id("client-1")
            .build()
    }

    #[test]
    fn builds_a_task_to_terminate_definition() {
        let definition = demo_spec().definition();
        assert_eq!(definition.name, "demo");
        assert_eq!(definition.version, 1);
        assert_eq!(definition.nodes.len(), 2);
        assert_eq!(definition.edges.len(), 1);

        let task = definition.node("work").expect("task node");
        assert_eq!(task.kind, NodeKind::Task);
        assert_eq!(task.task_type, "echo");
        assert_eq!(task.recipient_key_id, "worker-1");
        assert_eq!(task.result_key_id, "client-1");

        let terminate = definition.node("done").expect("terminate node");
        assert_eq!(terminate.kind, NodeKind::Terminate);

        let edge = &definition.edges[0];
        assert_eq!(edge.from, "work");
        assert_eq!(edge.to, "done");
        assert_eq!(edge.branch_index, None);
    }

    #[test]
    fn edge_matches_the_declared_nodes() {
        let definition = demo_spec().definition();
        for edge in &definition.edges {
            assert!(definition.node(&edge.from).is_some());
            assert!(definition.node(&edge.to).is_some());
        }
    }
}
