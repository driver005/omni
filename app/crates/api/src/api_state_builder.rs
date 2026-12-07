use std::sync::Arc;

use errors::AppError;
use interfaces::{Clock, IdGenerator};
use orchestrator::Engine;

use crate::authorizer::Authorizer;
use crate::{
    ApiConfig, ApiState, CrudService, KeyApi, MandateApi, MessageApi, PaymentApi, PayoutApi,
    TaskApi, WebhookEndpointApi, WorkflowApi,
};

/// Builds [`ApiState`], failing when a required collaborator is missing.
#[derive(Default)]
pub struct ApiStateBuilder {
    tasks: Option<Arc<TaskApi>>,
    messages: Option<Arc<MessageApi>>,
    keys: Option<Arc<KeyApi>>,
    workflows: Option<Arc<WorkflowApi>>,
    payments: Option<Arc<PaymentApi>>,
    mandates: Option<Arc<MandateApi>>,
    payouts: Option<Arc<PayoutApi>>,
    webhook_endpoints: Option<Arc<WebhookEndpointApi>>,
    crud: Option<Arc<CrudService>>,
    engine: Option<Arc<Engine>>,
    authorizer: Option<Arc<dyn Authorizer>>,
    ids: Option<Arc<dyn IdGenerator>>,
    clock: Option<Arc<dyn Clock>>,
    config: Option<ApiConfig>,
}

impl ApiStateBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the task service.
    #[must_use]
    pub fn tasks(mut self, tasks: Arc<TaskApi>) -> Self {
        self.tasks = Some(tasks);
        self
    }

    /// Sets the relay service.
    #[must_use]
    pub fn messages(mut self, messages: Arc<MessageApi>) -> Self {
        self.messages = Some(messages);
        self
    }

    /// Sets the prekey directory.
    #[must_use]
    pub fn keys(mut self, keys: Arc<KeyApi>) -> Self {
        self.keys = Some(keys);
        self
    }

    /// Sets the workflow service.
    #[must_use]
    pub fn workflows(mut self, workflows: Arc<WorkflowApi>) -> Self {
        self.workflows = Some(workflows);
        self
    }

    /// Sets the payments surface.
    #[must_use]
    pub fn payments(mut self, payments: Arc<PaymentApi>) -> Self {
        self.payments = Some(payments);
        self
    }

    /// Sets the mandate service.
    #[must_use]
    pub fn mandates(mut self, mandates: Arc<MandateApi>) -> Self {
        self.mandates = Some(mandates);
        self
    }

    /// Sets the payout service.
    #[must_use]
    pub fn payouts(mut self, payouts: Arc<PayoutApi>) -> Self {
        self.payouts = Some(payouts);
        self
    }

    /// Sets the merchant webhook endpoint service.
    #[must_use]
    pub fn webhook_endpoints(mut self, endpoints: Arc<WebhookEndpointApi>) -> Self {
        self.webhook_endpoints = Some(endpoints);
        self
    }

    /// Sets the generic CRUD service.
    #[must_use]
    pub fn crud(mut self, crud: Arc<CrudService>) -> Self {
        self.crud = Some(crud);
        self
    }

    /// Sets the DAG engine.
    #[must_use]
    pub fn engine(mut self, engine: Arc<Engine>) -> Self {
        self.engine = Some(engine);
        self
    }

    /// Sets the authorizer.
    #[must_use]
    pub fn authorizer(mut self, authorizer: Arc<dyn Authorizer>) -> Self {
        self.authorizer = Some(authorizer);
        self
    }

    /// Sets the id source.
    #[must_use]
    pub fn ids(mut self, ids: Arc<dyn IdGenerator>) -> Self {
        self.ids = Some(ids);
        self
    }

    /// Sets the clock.
    #[must_use]
    pub fn clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = Some(clock);
        self
    }

    /// Sets the API configuration.
    #[must_use]
    pub fn config(mut self, config: ApiConfig) -> Self {
        self.config = Some(config);
        self
    }

    /// Validates and builds the state.
    pub fn build(self) -> Result<ApiState, AppError> {
        let missing = |name: &str| AppError::Configuration(format!("api state is missing {name}"));
        Ok(ApiState::from_parts(
            self.tasks.ok_or_else(|| missing("tasks"))?,
            self.messages.ok_or_else(|| missing("messages"))?,
            self.keys.ok_or_else(|| missing("keys"))?,
            self.workflows.ok_or_else(|| missing("workflows"))?,
            self.payments.ok_or_else(|| missing("payments"))?,
            self.mandates.ok_or_else(|| missing("mandates"))?,
            self.payouts.ok_or_else(|| missing("payouts"))?,
            self.webhook_endpoints
                .ok_or_else(|| missing("webhook_endpoints"))?,
            self.crud.ok_or_else(|| missing("crud"))?,
            self.engine.ok_or_else(|| missing("engine"))?,
            self.authorizer.ok_or_else(|| missing("authorizer"))?,
            self.ids.ok_or_else(|| missing("ids"))?,
            self.clock.ok_or_else(|| missing("clock"))?,
            self.config.unwrap_or_default(),
        ))
    }
}
