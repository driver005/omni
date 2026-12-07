use serde::{Deserialize, Serialize};

/// Settings for the worker process, which owns the application database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerSettings {
    /// Stable worker identifier.
    pub id: String,
    /// Number of tasks executed concurrently.
    pub concurrency: usize,
    /// Base URL of the main server.
    pub engine_url: String,
    /// Application database connection string, owned by the worker.
    pub database_url: String,
    /// Secret used to sign result webhooks.
    pub webhook_secret: String,
    /// Delay between claim polls in milliseconds.
    pub poll_interval_ms: u64,
    /// Task types this worker claims.
    #[serde(default = "WorkerSettings::default_task_types")]
    pub task_types: Vec<String>,
}

impl WorkerSettings {
    fn default_task_types() -> Vec<String> {
        vec!["echo".to_owned()]
    }
}

impl Default for WorkerSettings {
    fn default() -> Self {
        Self {
            id: "worker-1".to_owned(),
            concurrency: 4,
            engine_url: "http://127.0.0.1:8080".to_owned(),
            database_url: String::new(),
            webhook_secret: String::new(),
            poll_interval_ms: 500,
            task_types: Self::default_task_types(),
        }
    }
}
