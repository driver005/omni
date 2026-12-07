use errors::AppError;

use crate::NewTask;

/// Builder for [`NewTask`].
#[derive(Debug, Default)]
pub struct NewTaskBuilder {
    workflow_id: Option<String>,
    node_id: Option<String>,
    task_type: Option<String>,
    input_ciphertext: Option<String>,
    input_key_id: Option<String>,
    branch_index: Option<u32>,
    join_node_id: Option<String>,
    result_key_id: String,
    attempt: u32,
    iteration: u32,
    max_attempts: Option<u32>,
    timeout_ms: u64,
}

impl NewTaskBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the owning execution id.
    #[must_use]
    pub fn workflow_id(mut self, value: impl Into<String>) -> Self {
        self.workflow_id = Some(value.into());
        self
    }

    /// Sets the node id.
    #[must_use]
    pub fn node_id(mut self, value: impl Into<String>) -> Self {
        self.node_id = Some(value.into());
        self
    }

    /// Sets the worker queue type.
    #[must_use]
    pub fn task_type(mut self, value: impl Into<String>) -> Self {
        self.task_type = Some(value.into());
        self
    }

    /// Sets the opaque encrypted input.
    #[must_use]
    pub fn input_ciphertext(mut self, value: impl Into<String>) -> Self {
        self.input_ciphertext = Some(value.into());
        self
    }

    /// Sets the input key id.
    #[must_use]
    pub fn input_key_id(mut self, value: impl Into<String>) -> Self {
        self.input_key_id = Some(value.into());
        self
    }

    /// Sets the branch index.
    #[must_use]
    pub fn branch_index(mut self, value: u32) -> Self {
        self.branch_index = Some(value);
        self
    }

    /// Sets the consuming join node.
    #[must_use]
    pub fn result_key_id(mut self, value: impl Into<String>) -> Self {
        self.result_key_id = value.into();
        self
    }

    pub fn join_node_id(mut self, value: impl Into<String>) -> Self {
        self.join_node_id = Some(value.into());
        self
    }

    /// Sets the consumed attempt counter.
    #[must_use]
    pub fn attempt(mut self, value: u32) -> Self {
        self.attempt = value;
        self
    }

    /// Sets the loop iteration.
    #[must_use]
    pub fn iteration(mut self, value: u32) -> Self {
        self.iteration = value;
        self
    }

    /// Sets the attempt budget. Defaults to 1.
    #[must_use]
    pub fn max_attempts(mut self, value: u32) -> Self {
        self.max_attempts = Some(value);
        self
    }

    /// Sets the worker timeout hint.
    #[must_use]
    pub fn timeout_ms(mut self, value: u64) -> Self {
        self.timeout_ms = value;
        self
    }

    /// Validates required fields and builds the request.
    pub fn build(self) -> Result<NewTask, AppError> {
        let required = |value: Option<String>, field: &str| {
            value
                .filter(|text| !text.is_empty())
                .ok_or_else(|| AppError::bad_request(format!("task {field} is required")))
        };

        Ok(NewTask {
            workflow_id: required(self.workflow_id, "workflow_id")?,
            node_id: required(self.node_id, "node_id")?,
            task_type: required(self.task_type, "task_type")?,
            input_ciphertext: self.input_ciphertext.unwrap_or_default(),
            input_key_id: required(self.input_key_id, "input_key_id")?,
            branch_index: self.branch_index,
            join_node_id: self.join_node_id,
            result_key_id: self.result_key_id,
            attempt: self.attempt,
            iteration: self.iteration,
            max_attempts: self.max_attempts.unwrap_or(1).max(1),
            timeout_ms: self.timeout_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::NewTaskBuilder;

    fn valid() -> NewTaskBuilder {
        NewTaskBuilder::new()
            .workflow_id("exec-1")
            .node_id("node-a")
            .task_type("resize")
            .input_ciphertext("cipher")
            .input_key_id("key-1")
    }

    #[test]
    fn build_fills_defaults() {
        let task = valid().build().expect("task builds");

        assert_eq!(task.workflow_id(), "exec-1");
        assert_eq!(task.max_attempts(), 1);
        assert_eq!(task.attempt(), 0);
        assert!(task.branch_index().is_none());
    }

    #[test]
    fn build_rejects_blank_task_type() {
        let error = NewTaskBuilder::new()
            .workflow_id("exec-1")
            .node_id("node-a")
            .task_type("")
            .input_key_id("key-1")
            .build()
            .expect_err("blank task type must be rejected");

        assert!(error.to_string().contains("task_type"));
    }

    #[test]
    fn build_keeps_empty_ciphertext() {
        let task = NewTaskBuilder::new()
            .workflow_id("exec-1")
            .node_id("node-a")
            .task_type("noop")
            .input_key_id("key-1")
            .build()
            .expect("task builds");

        assert_eq!(task.input_ciphertext(), "");
    }
}
