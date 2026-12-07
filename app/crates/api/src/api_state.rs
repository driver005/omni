use std::sync::Arc;

use interfaces::{Clock, IdGenerator};
use orchestrator::Engine;

use crate::authorizer::Authorizer;
use crate::{
    ApiConfig, CrudService, KeyApi, MandateApi, MessageApi, PaymentApi, PayoutApi, TaskApi,
    WebhookEndpointApi, WorkflowApi,
};

/// Everything a generated handler needs at request time.
pub struct ApiState {
    tasks: Arc<TaskApi>,
    messages: Arc<MessageApi>,
    keys: Arc<KeyApi>,
    workflows: Arc<WorkflowApi>,
    payments: Arc<PaymentApi>,
    mandates: Arc<MandateApi>,
    payouts: Arc<PayoutApi>,
    webhook_endpoints: Arc<WebhookEndpointApi>,
    crud: Arc<CrudService>,
    engine: Arc<Engine>,
    authorizer: Arc<dyn Authorizer>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    config: ApiConfig,
}

impl ApiState {
    /// Assembles the state from already built services.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub(crate) fn from_parts(
        tasks: Arc<TaskApi>,
        messages: Arc<MessageApi>,
        keys: Arc<KeyApi>,
        workflows: Arc<WorkflowApi>,
        payments: Arc<PaymentApi>,
        mandates: Arc<MandateApi>,
        payouts: Arc<PayoutApi>,
        webhook_endpoints: Arc<WebhookEndpointApi>,
        crud: Arc<CrudService>,
        engine: Arc<Engine>,
        authorizer: Arc<dyn Authorizer>,
        ids: Arc<dyn IdGenerator>,
        clock: Arc<dyn Clock>,
        config: ApiConfig,
    ) -> Self {
        Self {
            tasks,
            messages,
            keys,
            workflows,
            payments,
            mandates,
            payouts,
            webhook_endpoints,
            crud,
            engine,
            authorizer,
            ids,
            clock,
            config,
        }
    }

    /// Task service.
    #[must_use]
    pub fn tasks(&self) -> &Arc<TaskApi> {
        &self.tasks
    }

    /// Relay service.
    #[must_use]
    pub fn messages(&self) -> &Arc<MessageApi> {
        &self.messages
    }

    /// Prekey directory.
    #[must_use]
    pub fn keys(&self) -> &Arc<KeyApi> {
        &self.keys
    }

    /// Workflow definitions.
    #[must_use]
    pub fn workflows(&self) -> &Arc<WorkflowApi> {
        &self.workflows
    }

    /// Blind payments surface.
    #[must_use]
    pub fn payments(&self) -> &Arc<PaymentApi> {
        &self.payments
    }

    /// Mandate service.
    #[must_use]
    pub fn mandates(&self) -> &Arc<MandateApi> {
        &self.mandates
    }

    /// Payout service.
    #[must_use]
    pub fn payouts(&self) -> &Arc<PayoutApi> {
        &self.payouts
    }

    /// Merchant webhook endpoint service.
    #[must_use]
    pub fn webhook_endpoints(&self) -> &Arc<WebhookEndpointApi> {
        &self.webhook_endpoints
    }

    /// Generic generated-table CRUD service.
    #[must_use]
    pub fn crud(&self) -> &Arc<CrudService> {
        &self.crud
    }

    /// Blind DAG engine.
    #[must_use]
    pub fn engine(&self) -> &Arc<Engine> {
        &self.engine
    }

    /// Request authorizer.
    #[must_use]
    pub fn authorizer(&self) -> &Arc<dyn Authorizer> {
        &self.authorizer
    }

    /// Identifier source.
    #[must_use]
    pub fn ids(&self) -> &Arc<dyn IdGenerator> {
        &self.ids
    }

    /// Wall clock.
    #[must_use]
    pub fn clock(&self) -> &Arc<dyn Clock> {
        &self.clock
    }

    /// API configuration.
    #[must_use]
    pub fn config(&self) -> &ApiConfig {
        &self.config
    }
}
