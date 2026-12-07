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
    PaymentCreate,
    PaymentGet,
    PaymentAttempts,
    PaymentConfirm,
    PaymentCapture,
    PaymentRefund,
    PaymentVoid,
    PaymentSync,
    RefundGet,
    RefundSync,
    MandateGet,
    MandateRevoke,
    PayoutCreate,
    PayoutGet,
    PayoutCancel,
    WebhookEndpointCreate,
    WebhookEndpointList,
    WebhookEndpointDelete,
    GenericCrud,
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
            | Self::ExecutionGet
            | Self::PaymentGet
            | Self::PaymentAttempts
            | Self::RefundGet
            | Self::MandateGet
            | Self::PayoutGet
            | Self::WebhookEndpointList
            | Self::GenericCrud => Method::Get,
            Self::KeyPut => Method::Put,
            Self::WebhookEndpointDelete => Method::Delete,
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
            Self::PaymentCreate => format!("{base}/payments"),
            Self::PaymentGet => format!("{base}/payments/{{id}}"),
            Self::PaymentAttempts => format!("{base}/payments/{{id}}/attempts"),
            Self::PaymentConfirm => format!("{base}/payments/{{id}}/confirm"),
            Self::PaymentCapture => format!("{base}/payments/{{id}}/capture"),
            Self::PaymentRefund => format!("{base}/payments/{{id}}/refund"),
            Self::PaymentVoid => format!("{base}/payments/{{id}}/void"),
            Self::PaymentSync => format!("{base}/payments/{{id}}/sync"),
            Self::RefundGet => format!("{base}/refunds/{{id}}"),
            Self::RefundSync => format!("{base}/refunds/{{id}}/sync"),
            Self::MandateGet => format!("{base}/mandates/{{id}}"),
            Self::MandateRevoke => format!("{base}/mandates/{{id}}/revoke"),
            Self::PayoutCreate => format!("{base}/payouts"),
            Self::PayoutGet => format!("{base}/payouts/{{id}}"),
            Self::PayoutCancel => format!("{base}/payouts/{{id}}/cancel"),
            Self::WebhookEndpointCreate | Self::WebhookEndpointList => {
                format!("{base}/webhook-endpoints")
            }
            Self::WebhookEndpointDelete => format!("{base}/webhook-endpoints/{{id}}"),
            Self::GenericCrud => String::new(),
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
            Self::PaymentCreate,
            Self::PaymentGet,
            Self::PaymentAttempts,
            Self::PaymentConfirm,
            Self::PaymentCapture,
            Self::PaymentRefund,
            Self::PaymentVoid,
            Self::PaymentSync,
            Self::RefundGet,
            Self::RefundSync,
            Self::MandateGet,
            Self::MandateRevoke,
            Self::PayoutCreate,
            Self::PayoutGet,
            Self::PayoutCancel,
            Self::WebhookEndpointCreate,
            Self::WebhookEndpointList,
            Self::WebhookEndpointDelete,
        ]
    }
}

#[cfg(test)]
mod tests {
    use routing::Method;

    use super::ApiOperation;

    #[test]
    fn payment_collection_uses_post_on_the_base_path() {
        let operation = ApiOperation::PaymentCreate;
        assert_eq!(operation.method(), Method::Post);
        assert_eq!(operation.path("/v1"), "/v1/payments");
    }

    #[test]
    fn payment_lookup_uses_get_with_an_id_segment() {
        let operation = ApiOperation::PaymentGet;
        assert_eq!(operation.method(), Method::Get);
        assert_eq!(operation.path("/v1/"), "/v1/payments/{id}");
    }

    #[test]
    fn payment_mutations_are_posts_under_the_payment_id() {
        let expected = [
            (ApiOperation::PaymentConfirm, "/v1/payments/{id}/confirm"),
            (ApiOperation::PaymentCapture, "/v1/payments/{id}/capture"),
            (ApiOperation::PaymentRefund, "/v1/payments/{id}/refund"),
        ];
        for (operation, path) in expected {
            assert_eq!(operation.method(), Method::Post);
            assert_eq!(operation.path("/v1"), path);
        }
    }

    #[test]
    fn all_mounts_every_payment_operation() {
        let all = ApiOperation::all();
        for operation in [
            ApiOperation::PaymentCreate,
            ApiOperation::PaymentGet,
            ApiOperation::PaymentConfirm,
            ApiOperation::PaymentCapture,
            ApiOperation::PaymentRefund,
        ] {
            assert!(all.contains(&operation));
        }
    }

    #[test]
    fn payment_operations_require_the_bearer_token() {
        for operation in [
            ApiOperation::PaymentCreate,
            ApiOperation::PaymentGet,
            ApiOperation::PaymentConfirm,
            ApiOperation::PaymentCapture,
            ApiOperation::PaymentRefund,
        ] {
            assert!(!operation.is_public());
            assert!(!operation.is_signature_protected());
        }
    }
}
