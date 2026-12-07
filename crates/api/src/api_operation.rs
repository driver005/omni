use routing::Method;

/// One mountable operation of the generated REST surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiOperation {
    Health,
    TaskList,
    TaskCreate,
    TaskClaim,
    TaskResult,
    TaskRenew,
    MessageEnqueue,
    MessagePull,
    MessageAck,
    MessageNack,
    KeyPut,
    KeyGet,
    WorkflowUpsert,
    WorkflowGet,
    WorkflowStart,
    ExecutionGet,
}

impl ApiOperation {
    /// HTTP verb for the operation.
    #[must_use]
    pub fn method(&self) -> Method {
        match self {
            Self::Health
            | Self::TaskList
            | Self::KeyGet
            | Self::WorkflowGet
            | Self::ExecutionGet => Method::Get,
            Self::KeyPut => Method::Put,
            _ => Method::Post,
        }
    }

    /// Route template, with `{base}` replaced by the configured API prefix.
    #[must_use]
    pub fn path(&self, base: &str) -> String {
        let base = base.trim_end_matches('/');
        match self {
            Self::Health => "/health".to_owned(),
            Self::TaskList | Self::TaskCreate => format!("{base}/tasks"),
            Self::TaskClaim => format!("{base}/tasks/claim"),
            Self::TaskResult => format!("{base}/tasks/{{id}}/result"),
            Self::TaskRenew => format!("{base}/tasks/{{id}}/renew"),
            Self::MessageEnqueue => format!("{base}/messages"),
            Self::MessagePull => format!("{base}/messages/pull"),
            Self::MessageAck => format!("{base}/messages/{{id}}/ack"),
            Self::MessageNack => format!("{base}/messages/{{id}}/nack"),
            Self::KeyPut | Self::KeyGet => format!("{base}/keys/{{id}}"),
            Self::WorkflowUpsert => format!("{base}/workflows"),
            Self::WorkflowGet => format!("{base}/workflows/{{name}}/{{version}}"),
            Self::WorkflowStart => format!("{base}/workflows/start"),
            Self::ExecutionGet => format!("{base}/executions/{{id}}"),
        }
    }

    /// Health is reachable without credentials.
    #[must_use]
    pub fn is_public(&self) -> bool {
        matches!(self, Self::Health)
    }

    /// Result webhooks authenticate with an HMAC signature, not a bearer token.
    #[must_use]
    pub fn is_signature_protected(&self) -> bool {
        matches!(self, Self::TaskResult)
    }

    /// Every operation the router mounts.
    #[must_use]
    pub fn all() -> Vec<Self> {
        vec![
            Self::Health,
            Self::TaskList,
            Self::TaskCreate,
            Self::TaskClaim,
            Self::TaskResult,
            Self::TaskRenew,
            Self::MessageEnqueue,
            Self::MessagePull,
            Self::MessageAck,
            Self::MessageNack,
            Self::KeyPut,
            Self::KeyGet,
            Self::WorkflowUpsert,
            Self::WorkflowGet,
            Self::WorkflowStart,
            Self::ExecutionGet,
        ]
    }
}
