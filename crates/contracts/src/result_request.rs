use serde::{Deserialize, Serialize};

use crate::control_token::ControlToken;

/// Worker result webhook body. Everything except the control token and signature is ciphertext.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultRequest {
    pub task_id: String,
    pub success: bool,
    pub output_ciphertext: String,
    pub output_key_id: String,
    #[serde(default)]
    pub control_token: Option<ControlToken>,
    pub signature: String,
}
