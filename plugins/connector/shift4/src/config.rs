use errors::AppError;
use settings::{Settings, SettingsLoader};

use crate::shift4_settings::Shift4Settings;
use crate::shift4_settings_loader::Shift4SettingsLoader;
use crate::task_operation::TaskOperation;

/// Fully loaded connector-worker configuration.
///
/// Shared worker and auth fields come from [`SettingsLoader`]; Shift4 credentials come from
/// [`Shift4SettingsLoader`]. The default `echo` task type is replaced with the Shift4 task
/// types so a stock deployment claims connector work.
#[derive(Debug, Clone)]
pub struct ConnectorConfig {
    worker: Settings,
    shift4: Shift4Settings,
}

impl ConnectorConfig {
    /// Loads both configuration sources and validates the task types.
    pub fn load() -> Result<Self, AppError> {
        let mut worker = SettingsLoader::new().load()?;
        let is_default_echo = worker.worker.task_types.len() == 1
            && worker
                .worker
                .task_types
                .first()
                .is_some_and(|value| value == "echo");
        if worker.worker.task_types.is_empty() || is_default_echo {
            worker.worker.task_types = TaskOperation::default_task_types();
        }
        for task_type in &worker.worker.task_types {
            if TaskOperation::from_task_type(task_type).is_none() {
                return Err(AppError::Configuration(format!(
                    "unsupported connector task type: {task_type}"
                )));
            }
        }
        let shift4 = Shift4SettingsLoader::new().load()?;
        Ok(Self { worker, shift4 })
    }

    /// Shared worker, auth, and engine settings.
    #[must_use]
    pub fn worker(&self) -> &Settings {
        &self.worker
    }

    /// Shift4 credentials and endpoint selection.
    #[must_use]
    pub fn shift4(&self) -> &Shift4Settings {
        &self.shift4
    }
}
