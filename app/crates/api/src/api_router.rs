use std::sync::Arc;

use errors::AppError;
use routing::RouteTableBuilder;

use crate::{ApiConfig, ApiHandler, ApiOperation, ApiState, CrudRouter};

/// Mounts every generated operation onto any routing backend.
pub struct ApiRouter {
    state: Arc<ApiState>,
    config: ApiConfig,
}

impl ApiRouter {
    /// Binds the generated surface to shared state.
    #[must_use]
    pub fn new(state: Arc<ApiState>, config: ApiConfig) -> Self {
        Self { state, config }
    }

    /// Adds every route to a route-table builder.
    #[must_use]
    pub fn install(&self, mut builder: RouteTableBuilder) -> RouteTableBuilder {
        for operation in ApiOperation::all() {
            builder = builder.add(
                operation.method(),
                operation.path(&self.config.base_path),
                Arc::new(ApiHandler::new(operation, Arc::clone(&self.state))),
            );
        }
        CrudRouter::install(
            builder,
            Arc::clone(self.state.crud()),
            Arc::clone(self.state.authorizer()),
        )
    }

    /// Freezes the route table for a server backend.
    pub fn freeze(&self) -> routing::Router {
        self.install(RouteTableBuilder::new()).freeze()
    }

    /// Declares the mounted operations, for drift checks against the generator.
    #[must_use]
    pub fn operations(&self) -> Vec<(routing::Method, String)> {
        ApiOperation::all()
            .into_iter()
            .map(|operation| (operation.method(), operation.path(&self.config.base_path)))
            .collect()
    }

    /// Fails when the API token and webhook secret disagree on non-empty values.
    pub fn validate(&self, api_token: &str, webhook_secret: &str) -> Result<(), AppError> {
        if !api_token.is_empty() && api_token == webhook_secret {
            return Err(AppError::Configuration(
                "api token and webhook secret must differ".to_owned(),
            ));
        }
        Ok(())
    }
}
