use errors::AppError;

/// Task creation request as the engine sees it.
///
/// This carries control metadata only; the payload is the opaque ciphertext string that the
/// engine received from its caller.
#[derive(Debug, Clone)]
pub struct NewTask {
    pub(crate) workflow_id: String,
    pub(crate) node_id: String,
    pub(crate) task_type: String,
    pub(crate) input_ciphertext: String,
    pub(crate) input_key_id: String,
    pub(crate) branch_index: Option<u32>,
    pub(crate) join_node_id: Option<String>,
    pub(crate) result_key_id: String,
    pub(crate) attempt: u32,
    pub(crate) iteration: u32,
    pub(crate) max_attempts: u32,
    pub(crate) timeout_ms: u64,
}

impl NewTask {
    /// Starts building a task request.
    #[must_use]
    pub fn builder() -> crate::NewTaskBuilder {
        crate::NewTaskBuilder::new()
    }

    /// Creates a task request with default control metadata.
    pub fn new(
        workflow_id: impl Into<String>,
        node_id: impl Into<String>,
        task_type: impl Into<String>,
        input_ciphertext: impl Into<String>,
        input_key_id: impl Into<String>,
    ) -> Result<Self, AppError> {
        Self::builder()
            .workflow_id(workflow_id)
            .node_id(node_id)
            .task_type(task_type)
            .input_ciphertext(input_ciphertext)
            .input_key_id(input_key_id)
            .build()
    }

    /// Owning workflow execution.
    #[must_use]
    pub fn workflow_id(&self) -> &str {
        &self.workflow_id
    }

    /// Node this task belongs to.
    #[must_use]
    pub fn node_id(&self) -> &str {
        &self.node_id
    }

    /// Worker queue type.
    #[must_use]
    pub fn task_type(&self) -> &str {
        &self.task_type
    }

    /// Opaque encrypted input.
    #[must_use]
    pub fn input_ciphertext(&self) -> &str {
        &self.input_ciphertext
    }

    /// Key id for the encrypted input.
    #[must_use]
    pub fn input_key_id(&self) -> &str {
        &self.input_key_id
    }

    /// Key id the worker encrypts its result to.
    #[must_use]
    pub fn result_key_id(&self) -> &str {
        &self.result_key_id
    }

    /// Branch index inside a fork.
    #[must_use]
    pub fn branch_index(&self) -> Option<u32> {
        self.branch_index
    }

    /// Join node that will consume this task.
    #[must_use]
    pub fn join_node_id(&self) -> Option<&str> {
        self.join_node_id.as_deref()
    }

    /// Attempts already consumed.
    #[must_use]
    pub fn attempt(&self) -> u32 {
        self.attempt
    }

    /// Loop iteration.
    #[must_use]
    pub fn iteration(&self) -> u32 {
        self.iteration
    }

    /// Attempt budget.
    #[must_use]
    pub fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Worker timeout hint in milliseconds.
    #[must_use]
    pub fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }
}
