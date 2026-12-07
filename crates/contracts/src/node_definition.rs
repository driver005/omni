use serde::{Deserialize, Serialize};

use crate::join_policy::JoinPolicy;
use crate::node_kind::NodeKind;

/// One node in a workflow definition. Contains routing metadata only, never payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeDefinition {
    pub id: String,
    pub kind: NodeKind,
    #[serde(default)]
    pub task_type: String,
    #[serde(default)]
    pub recipient_key_id: String,
    /// Key id the worker encrypts its result to.
    #[serde(default)]
    pub result_key_id: String,
    #[serde(default)]
    pub branches: Vec<String>,
    #[serde(default)]
    pub join_policy: JoinPolicy,
    #[serde(default = "NodeDefinition::default_attempts")]
    pub max_attempts: u32,
    #[serde(default)]
    pub timeout_ms: u64,
    #[serde(default = "NodeDefinition::default_iterations")]
    pub max_iterations: u32,
}

impl NodeDefinition {
    fn default_attempts() -> u32 {
        3
    }

    fn default_iterations() -> u32 {
        1
    }
}
