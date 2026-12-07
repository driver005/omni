use chrono::{DateTime, Utc};

use crate::ExecutionStatus;

/// Stored state of one workflow execution.
#[derive(Debug, Clone)]
pub struct ExecutionRecord {
    id: String,
    name: String,
    version: u32,
    status: ExecutionStatus,
    input_ciphertext: String,
    input_key_id: String,
    recipient_key_id: String,
    child_execution_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl ExecutionRecord {
    /// Creates a running execution.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        version: u32,
        input_ciphertext: impl Into<String>,
        input_key_id: impl Into<String>,
        recipient_key_id: impl Into<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: id.into(),
            name: name.into(),
            version,
            status: ExecutionStatus::Running,
            input_ciphertext: input_ciphertext.into(),
            input_key_id: input_key_id.into(),
            recipient_key_id: recipient_key_id.into(),
            child_execution_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Execution identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Workflow definition name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Workflow definition version.
    #[must_use]
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Current status.
    #[must_use]
    pub fn status(&self) -> ExecutionStatus {
        self.status
    }

    /// Seed ciphertext for the DAG.
    #[must_use]
    pub fn input_ciphertext(&self) -> &str {
        &self.input_ciphertext
    }

    /// Key id for the seed ciphertext.
    #[must_use]
    pub fn input_key_id(&self) -> &str {
        &self.input_key_id
    }

    /// Key id the execution result is produced for.
    #[must_use]
    pub fn recipient_key_id(&self) -> &str {
        &self.recipient_key_id
    }

    /// Child execution spawned by a SUB_WORKFLOW node, when known.
    #[must_use]
    pub fn child_execution_id(&self) -> Option<&str> {
        self.child_execution_id.as_deref()
    }

    /// Creation time.
    #[must_use]
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    /// Last mutation time.
    #[must_use]
    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    /// Replaces the status.
    pub fn set_status(&mut self, status: ExecutionStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    /// Records the child execution id.
    pub fn set_child_execution(&mut self, child_execution_id: impl Into<String>) {
        self.child_execution_id = Some(child_execution_id.into());
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::ExecutionRecord;
    use crate::ExecutionStatus;

    #[test]
    fn new_execution_is_running() {
        let record = ExecutionRecord::new("exec-1", "ingest", 2, "cipher", "key-1", "key-2");

        assert_eq!(record.status(), ExecutionStatus::Running);
        assert_eq!(record.version(), 2);
        assert!(record.child_execution_id().is_none());
    }

    #[test]
    fn child_execution_is_recorded() {
        let mut record = ExecutionRecord::new("exec-1", "ingest", 1, "cipher", "key-1", "key-2");
        record.set_child_execution("child-1");

        assert_eq!(record.child_execution_id(), Some("child-1"));
    }
}
