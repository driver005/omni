use errors::AppError;
use settings::{Settings, SettingsLoader};

use crate::credential_loader::CredentialLoader;
use crate::credentials::Credentials;
use crate::provider::Provider;

/// Fully loaded connector-worker configuration.
///
/// Shared worker and auth fields come from the settings crate; provider credentials come from the
/// generic credential loader. When the shared settings still carry the default `echo` task type it
/// is replaced with the provider's task types, so a stock deployment claims connector work.
#[derive(Debug, Clone)]
pub struct ConnectorConfig {
    worker: Settings,
    credentials: Credentials,
}

impl ConnectorConfig {
    /// Loads shared settings and the credentials declared by `P`.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when settings are invalid, a configured task type does not
    /// belong to this provider, or a credential is missing or malformed.
    pub fn load<P: Provider>() -> Result<Self, AppError> {
        let mut worker = SettingsLoader::new().load()?;
        let is_default_echo = worker.worker.task_types.len() == 1
            && worker
                .worker
                .task_types
                .first()
                .is_some_and(|value| value == "echo");
        if worker.worker.task_types.is_empty() || is_default_echo {
            worker.worker.task_types = P::task_types();
        }
        for task_type in &worker.worker.task_types {
            if !P::accepts_task_type(task_type) {
                return Err(AppError::Configuration(format!(
                    "unsupported connector task type: {task_type}"
                )));
            }
        }
        let credentials = CredentialLoader::from_process()?.load::<P>()?;
        Ok(Self {
            worker,
            credentials,
        })
    }

    /// Shared worker, auth, and engine settings.
    #[must_use]
    pub fn worker(&self) -> &Settings {
        &self.worker
    }

    /// Validated provider credentials.
    #[must_use]
    pub fn credentials(&self) -> &Credentials {
        &self.credentials
    }
}
