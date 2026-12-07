use serde::{Deserialize, Serialize};

use crate::auth::AuthSettings;
use crate::database::DatabaseSettings;
use crate::server::ServerSettings;
use crate::signal::SignalSettings;
use crate::worker::WorkerSettings;

/// Full process configuration, loaded once at boot.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    /// Transport settings.
    #[serde(default)]
    pub server: ServerSettings,
    /// Control database settings.
    #[serde(default)]
    pub database: DatabaseSettings,
    /// Worker settings.
    #[serde(default)]
    pub worker: WorkerSettings,
    /// Signal session policy.
    #[serde(default)]
    pub signal: SignalSettings,
    /// Auth secrets.
    #[serde(default)]
    pub auth: AuthSettings,
}
