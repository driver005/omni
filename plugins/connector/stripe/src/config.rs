use errors::AppError;
use settings::{Settings, SettingsLoader};

use crate::stripe_settings::StripeSettings;
use crate::stripe_settings_loader::StripeSettingsLoader;
use crate::task_operation::TaskOperation;

/// Fully loaded connector-worker configuration.
///
/// Shared worker and auth fields come from [`SettingsLoader`]; Stripe credentials come from
/// [`StripeSettingsLoader`]. The default `echo` task type is replaced with the Stripe task
/// types so a stock deployment claims connector work.
#[derive(Debug, Clone)]
pub struct ConnectorConfig {
    worker: Settings,
    stripe: StripeSettings,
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
        let stripe = StripeSettingsLoader::new().load()?;
        Ok(Self { worker, stripe })
    }

    /// Shared worker, auth, and engine settings.
    #[must_use]
    pub fn worker(&self) -> &Settings {
        &self.worker
    }

    /// Stripe credentials and endpoint selection.
    #[must_use]
    pub fn stripe(&self) -> &StripeSettings {
        &self.stripe
    }
}
