use serde::{Deserialize, Serialize};

/// Request to start a workflow execution from a definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartWorkflow {
    pub name: String,
    #[serde(default)]
    pub version: u32,
    pub input_ciphertext: String,
    pub input_key_id: String,
    pub recipient_key_id: String,
}
