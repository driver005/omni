use contracts::ControlToken;

/// Worker result as the engine consumes it.
///
/// `output_ciphertext` is opaque. The engine stores it and hands it to the store; it never
/// decrypts and never logs it.
#[derive(Debug, Clone)]
pub struct TaskOutcome {
    success: bool,
    output_ciphertext: String,
    output_key_id: String,
    control_token: Option<ControlToken>,
}

impl TaskOutcome {
    /// Creates a successful outcome with no control token.
    #[must_use]
    pub fn success(output_ciphertext: impl Into<String>, output_key_id: impl Into<String>) -> Self {
        Self {
            success: true,
            output_ciphertext: output_ciphertext.into(),
            output_key_id: output_key_id.into(),
            control_token: None,
        }
    }

    /// Creates a failed outcome with no control token.
    #[must_use]
    pub fn failure() -> Self {
        Self {
            success: false,
            output_ciphertext: String::new(),
            output_key_id: String::new(),
            control_token: None,
        }
    }

    /// Creates an outcome with explicit fields.
    #[must_use]
    pub fn new(success: bool, output_ciphertext: impl Into<String>) -> Self {
        Self {
            success,
            output_ciphertext: output_ciphertext.into(),
            output_key_id: String::new(),
            control_token: None,
        }
    }

    /// Attaches the verified control metadata returned by the worker.
    #[must_use]
    pub fn with_control_token(mut self, token: ControlToken) -> Self {
        self.control_token = Some(token);
        self
    }

    /// Sets the output key id.
    #[must_use]
    pub fn with_output_key(mut self, key_id: impl Into<String>) -> Self {
        self.output_key_id = key_id.into();
        self
    }

    /// Whether the worker reported success.
    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.success
    }

    /// Opaque encrypted output.
    #[must_use]
    pub fn output_ciphertext(&self) -> &str {
        &self.output_ciphertext
    }

    /// Key id for the encrypted output.
    #[must_use]
    pub fn output_key_id(&self) -> &str {
        &self.output_key_id
    }

    /// Control metadata, when the node kind expects it.
    #[must_use]
    pub fn control_token(&self) -> Option<&ControlToken> {
        self.control_token.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use contracts::ControlToken;

    use super::TaskOutcome;

    #[test]
    fn success_carries_ciphertext_and_key() {
        let outcome = TaskOutcome::success("out", "key-2");
        assert!(outcome.succeeded());
        assert_eq!(outcome.output_ciphertext(), "out");
        assert_eq!(outcome.output_key_id(), "key-2");
    }

    #[test]
    fn control_token_is_optional() {
        let plain = TaskOutcome::failure();
        assert!(plain.control_token().is_none());

        let with_token =
            TaskOutcome::success("out", "key").with_control_token(ControlToken::default());
        assert!(with_token.control_token().is_some());
    }
}
