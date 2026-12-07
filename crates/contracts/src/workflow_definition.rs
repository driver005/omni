use serde::{Deserialize, Serialize};

use crate::node_definition::NodeDefinition;
use crate::workflow_edge::WorkflowEdge;

/// A versioned workflow definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    pub name: String,
    pub version: u32,
    pub nodes: Vec<NodeDefinition>,
    pub edges: Vec<WorkflowEdge>,
}

impl WorkflowDefinition {
    /// Finds a node by id.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&NodeDefinition> {
        self.nodes.iter().find(|node| node.id == id)
    }

    /// Successors of a node, optionally filtered to one branch.
    #[must_use]
    pub fn successors(&self, id: &str, branch: Option<u32>) -> Vec<&WorkflowEdge> {
        self.edges
            .iter()
            .filter(|edge| edge.from == id)
            .filter(|edge| match (branch, edge.branch_index) {
                (Some(wanted), Some(index)) => wanted == index,
                (Some(_), None) => false,
                (None, _) => true,
            })
            .collect()
    }
}
