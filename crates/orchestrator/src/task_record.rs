use chrono::{DateTime, Utc};
use contracts::{ControlToken, TaskStatus};

/// Stored state of one task instance.
///
/// Every payload field holds ciphertext exactly as the caller supplied it. The orchestrator
/// copies these strings around and never interprets them.
#[derive(Debug, Clone)]
pub struct TaskRecord {
    id: String,
    workflow_id: String,
    node_id: String,
    task_type: String,
    status: TaskStatus,
    attempt: u32,
    max_attempts: u32,
    iteration: u32,
    input_ciphertext: String,
    input_key_id: String,
    output_ciphertext: Option<String>,
    output_key_id: Option<String>,
    branch_index: Option<u32>,
    join_node_id: Option<String>,
    control_token: Option<ControlToken>,
    error_code: Option<String>,
    lease_until: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TaskRecord {
    /// Creates a queued task record at attempt zero.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        workflow_id: impl Into<String>,
        node_id: impl Into<String>,
        task_type: impl Into<String>,
        input_ciphertext: impl Into<String>,
        input_key_id: impl Into<String>,
        max_attempts: u32,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: id.into(),
            workflow_id: workflow_id.into(),
            node_id: node_id.into(),
            task_type: task_type.into(),
            status: TaskStatus::Queued,
            attempt: 0,
            max_attempts: max_attempts.max(1),
            iteration: 0,
            input_ciphertext: input_ciphertext.into(),
            input_key_id: input_key_id.into(),
            output_ciphertext: None,
            output_key_id: None,
            branch_index: None,
            join_node_id: None,
            control_token: None,
            error_code: None,
            lease_until: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets the branch index assigned by a FORK or DYNAMIC_FORK.
    #[must_use]
    pub fn with_branch_index(mut self, branch_index: u32) -> Self {
        self.branch_index = Some(branch_index);
        self
    }

    /// Sets the join node that consumes this task.
    #[must_use]
    pub fn with_join_node(mut self, join_node_id: impl Into<String>) -> Self {
        self.join_node_id = Some(join_node_id.into());
        self
    }

    /// Sets the loop iteration this task belongs to.
    #[must_use]
    pub fn with_iteration(mut self, iteration: u32) -> Self {
        self.iteration = iteration;
        self
    }

    /// Sets the already consumed attempt counter (0 = first try pending).
    #[must_use]
    pub fn with_attempt(mut self, attempt: u32) -> Self {
        self.attempt = attempt;
        self
    }

    /// Task identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Owning workflow execution.
    #[must_use]
    pub fn workflow_id(&self) -> &str {
        &self.workflow_id
    }

    /// Node this task was spawned from.
    #[must_use]
    pub fn node_id(&self) -> &str {
        &self.node_id
    }

    /// Worker queue type.
    #[must_use]
    pub fn task_type(&self) -> &str {
        &self.task_type
    }

    /// Current lifecycle state.
    #[must_use]
    pub fn status(&self) -> TaskStatus {
        self.status
    }

    /// Attempts already consumed.
    #[must_use]
    pub fn attempt(&self) -> u32 {
        self.attempt
    }

    /// Attempt budget.
    #[must_use]
    pub fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Loop iteration of a DO_WHILE body.
    #[must_use]
    pub fn iteration(&self) -> u32 {
        self.iteration
    }

    /// Encrypted input, passed through untouched.
    #[must_use]
    pub fn input_ciphertext(&self) -> &str {
        &self.input_ciphertext
    }

    /// Key id the input was encrypted for.
    #[must_use]
    pub fn input_key_id(&self) -> &str {
        &self.input_key_id
    }

    /// Encrypted output, when the task finished.
    #[must_use]
    pub fn output_ciphertext(&self) -> Option<&str> {
        self.output_ciphertext.as_deref()
    }

    /// Key id the output was encrypted for.
    #[must_use]
    pub fn output_key_id(&self) -> Option<&str> {
        self.output_key_id.as_deref()
    }

    /// Branch index inside a fork, when applicable.
    #[must_use]
    pub fn branch_index(&self) -> Option<u32> {
        self.branch_index
    }

    /// Join node that consumes this task, when applicable.
    #[must_use]
    pub fn join_node_id(&self) -> Option<&str> {
        self.join_node_id.as_deref()
    }

    /// Last verified control token.
    #[must_use]
    pub fn control_token(&self) -> Option<&ControlToken> {
        self.control_token.as_ref()
    }

    /// Machine error code from the final failure.
    #[must_use]
    pub fn error_code(&self) -> Option<&str> {
        self.error_code.as_deref()
    }

    /// Lease expiry while a worker holds the task.
    #[must_use]
    pub fn lease_until(&self) -> Option<DateTime<Utc>> {
        self.lease_until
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

    /// Replaces the lifecycle state.
    pub fn set_status(&mut self, status: TaskStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    /// Replaces the attempt counter (store-level requeue).
    pub fn set_attempt(&mut self, attempt: u32) {
        self.attempt = attempt;
        self.updated_at = Utc::now();
    }

    /// Records the lease deadline.
    pub fn set_lease_until(&mut self, lease_until: Option<DateTime<Utc>>) {
        self.lease_until = lease_until;
        self.updated_at = Utc::now();
    }

    /// Records a verified control token.
    pub fn set_control_token(&mut self, control_token: Option<ControlToken>) {
        self.control_token = control_token;
        self.updated_at = Utc::now();
    }

    /// Records the encrypted output.
    pub fn set_output(&mut self, output_ciphertext: String, output_key_id: String) {
        self.output_ciphertext = Some(output_ciphertext);
        self.output_key_id = Some(output_key_id);
        self.updated_at = Utc::now();
    }

    /// Records the final failure code.
    pub fn set_error_code(&mut self, error_code: Option<String>) {
        self.error_code = error_code;
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use contracts::TaskStatus;

    use super::TaskRecord;

    #[test]
    fn new_record_starts_queued_at_attempt_zero() {
        let record = TaskRecord::new("t1", "exec", "node", "resize", "cipher", "key-1", 3);

        assert_eq!(record.status(), TaskStatus::Queued);
        assert_eq!(record.attempt(), 0);
        assert_eq!(record.max_attempts(), 3);
        assert!(record.lease_until().is_none());
    }

    #[test]
    fn mutators_track_status_and_output() {
        let mut record = TaskRecord::new("t1", "exec", "node", "resize", "cipher", "key-1", 1);
        record.set_output("out-cipher".to_owned(), "key-2".to_owned());
        record.set_status(TaskStatus::Completed);

        assert_eq!(record.output_ciphertext(), Some("out-cipher"));
        assert_eq!(record.output_key_id(), Some("key-2"));
        assert_eq!(record.status(), TaskStatus::Completed);
    }

    #[test]
    fn max_attempts_floors_at_one() {
        let record = TaskRecord::new("t1", "exec", "node", "resize", "cipher", "key-1", 0);
        assert_eq!(record.max_attempts(), 1);
    }
}
