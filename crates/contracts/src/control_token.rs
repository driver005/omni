use errors::AppError;
use serde::{Deserialize, Serialize};

/// The only plaintext fields a worker may return to the blind server.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlToken {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continue_loop: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub mac: String,
}

impl ControlToken {
    /// Rejects payload-shaped or oversized control tokens.
    pub fn validate_shape(&self) -> Result<(), AppError> {
        if self.mac.len() < 32 || self.mac.len() > 128 {
            return Err(AppError::bad_request("control token mac is invalid"));
        }
        if let Some(code) = self.error_code.as_ref()
            && (code.len() > 64 || !code.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
        {
            return Err(AppError::bad_request(
                "error_code must be an uppercase machine code",
            ));
        }
        if self.branch_count.is_some_and(|count| count > 4096) {
            return Err(AppError::bad_request("branch_count exceeds limit"));
        }
        Ok(())
    }

    /// The control payload that is covered by the MAC, serialized canonically.
    pub fn signing_payload(&self) -> Result<Vec<u8>, AppError> {
        let mut value = serde_json::to_value(self)?;
        if let Some(object) = value.as_object_mut() {
            object.remove("mac");
        }
        Ok(serde_json::to_vec(&value)?)
    }
}
