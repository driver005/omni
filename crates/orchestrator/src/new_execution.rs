use errors::AppError;

/// Execution creation request.
#[derive(Debug, Clone)]
pub struct NewExecution {
    name: String,
    version: u32,
    input_ciphertext: String,
    input_key_id: String,
    recipient_key_id: String,
}

impl NewExecution {
    /// Starts building an execution request.
    #[must_use]
    pub fn builder() -> crate::NewExecutionBuilder {
        crate::NewExecutionBuilder::new()
    }

    /// Workflow definition name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Workflow definition version. Zero means "latest".
    #[must_use]
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Seed ciphertext.
    #[must_use]
    pub fn input_ciphertext(&self) -> &str {
        &self.input_ciphertext
    }

    /// Key id for the seed ciphertext.
    #[must_use]
    pub fn input_key_id(&self) -> &str {
        &self.input_key_id
    }

    /// Key id the result is produced for.
    #[must_use]
    pub fn recipient_key_id(&self) -> &str {
        &self.recipient_key_id
    }
}

/// Builder for [`NewExecution`].
#[derive(Debug, Default)]
pub struct NewExecutionBuilder {
    name: Option<String>,
    version: u32,
    input_ciphertext: Option<String>,
    input_key_id: Option<String>,
    recipient_key_id: Option<String>,
}

impl NewExecutionBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the workflow name.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets the workflow version.
    #[must_use]
    pub fn version(mut self, value: u32) -> Self {
        self.version = value;
        self
    }

    /// Sets the seed ciphertext.
    #[must_use]
    pub fn input_ciphertext(mut self, value: impl Into<String>) -> Self {
        self.input_ciphertext = Some(value.into());
        self
    }

    /// Sets the seed key id.
    #[must_use]
    pub fn input_key_id(mut self, value: impl Into<String>) -> Self {
        self.input_key_id = Some(value.into());
        self
    }

    /// Sets the result recipient key id.
    #[must_use]
    pub fn recipient_key_id(mut self, value: impl Into<String>) -> Self {
        self.recipient_key_id = Some(value.into());
        self
    }

    /// Validates required fields and builds the request.
    pub fn build(self) -> Result<NewExecution, AppError> {
        let required = |value: Option<String>, field: &str| {
            value
                .filter(|text| !text.is_empty())
                .ok_or_else(|| AppError::bad_request(format!("execution {field} is required")))
        };

        Ok(NewExecution {
            name: required(self.name, "name")?,
            version: self.version,
            input_ciphertext: self.input_ciphertext.unwrap_or_default(),
            input_key_id: required(self.input_key_id, "input_key_id")?,
            recipient_key_id: required(self.recipient_key_id, "recipient_key_id")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::NewExecutionBuilder;

    #[test]
    fn build_requires_name() {
        let error = NewExecutionBuilder::new()
            .input_key_id("key-1")
            .recipient_key_id("key-2")
            .build()
            .expect_err("missing name must be rejected");

        assert!(error.to_string().contains("name"));
    }

    #[test]
    fn build_defaults_version_to_zero() {
        let execution = NewExecutionBuilder::new()
            .name("ingest")
            .input_key_id("key-1")
            .recipient_key_id("key-2")
            .build()
            .expect("execution builds");

        assert_eq!(execution.version(), 0);
        assert_eq!(execution.input_ciphertext(), "");
    }
}
