use serde::{Deserialize, Serialize};

/// Token and signature secrets used by the generated REST surface.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthSettings {
    /// Bearer token required by administrative routes; empty disables the check in dev mode.
    pub api_token: String,
    /// Secret used to verify worker result webhooks.
    pub webhook_secret: String,
}
