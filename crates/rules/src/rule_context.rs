/// Inputs to a rule decision.
#[derive(Debug, Clone)]
pub struct RuleContext {
    subject: String,
    action: String,
    resource: String,
}

impl RuleContext {
    /// Creates a context.
    #[must_use]
    pub fn new(
        subject: impl Into<String>,
        action: impl Into<String>,
        resource: impl Into<String>,
    ) -> Self {
        Self {
            subject: subject.into(),
            action: action.into(),
            resource: resource.into(),
        }
    }

    /// Principal making the request.
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// Action being attempted.
    #[must_use]
    pub fn action(&self) -> &str {
        &self.action
    }

    /// Resource being touched.
    #[must_use]
    pub fn resource(&self) -> &str {
        &self.resource
    }
}

#[cfg(test)]
mod tests {
    use super::RuleContext;

    #[test]
    fn context_exposes_its_fields() {
        let context = RuleContext::new("user:alice", "read", "doc-1");

        assert_eq!(context.subject(), "user:alice");
        assert_eq!(context.action(), "read");
        assert_eq!(context.resource(), "doc-1");
    }
}
