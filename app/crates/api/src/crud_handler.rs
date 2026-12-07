use std::sync::Arc;

use bytes::Bytes;
use errors::AppError;
use routing::{Handler, RequestContext};
use serde_json::Value;

use crate::crud_op::CrudOp;
use crate::crud_query::ListQuery;
use crate::crud_service::CrudService;
use crate::generated_tables::GeneratedTable;
use crate::{ApiOperation, Authorizer, JsonBody, JsonResponse, QueryParams};

/// Generic CRUD handler bound to one generated table.
pub struct CrudHandler {
    operation: CrudOp,
    table: &'static GeneratedTable,
    service: Arc<CrudService>,
    authorizer: Arc<dyn Authorizer>,
}

impl CrudHandler {
    /// Builds a handler for one table/operation pair.
    #[must_use]
    pub fn new(
        operation: CrudOp,
        table: &'static GeneratedTable,
        service: Arc<CrudService>,
        authorizer: Arc<dyn Authorizer>,
    ) -> Self {
        Self {
            operation,
            table,
            service,
            authorizer,
        }
    }

    fn path_param(&self, request: &http::Request<Bytes>) -> Result<String, AppError> {
        request
            .extensions()
            .get::<RequestContext>()
            .and_then(|context| context.param("id"))
            .map(str::to_owned)
            .ok_or_else(|| AppError::bad_request("missing id path parameter"))
    }

    async fn route(
        &self,
        request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError> {
        let response = JsonResponse;
        match self.operation {
            CrudOp::List => {
                let limit = QueryParams
                    .get(&request, "limit")
                    .and_then(|value| value.parse::<i64>().ok())
                    .unwrap_or(20)
                    .clamp(1, 100);
                let offset = QueryParams
                    .get(&request, "offset")
                    .and_then(|value| value.parse::<i64>().ok())
                    .unwrap_or(0)
                    .max(0);
                let mut params = QueryParams.all(&request);
                params.remove("limit");
                params.remove("offset");
                let sort = params.remove("sort");
                let query = ListQuery::new(
                    self.table,
                    params.into_iter().collect(),
                    sort,
                    limit,
                    offset,
                )?;
                let rows = self.service.list(self.table, &query).await?;
                response.ok(&rows)
            }
            CrudOp::Get => {
                let id = self.path_param(&request)?;
                let row = self.service.get(self.table, &id).await?;
                response.ok(&row)
            }
            CrudOp::Create => {
                let body: Value = JsonBody.parse(&request)?;
                let row = self.service.create(self.table, &body).await?;
                response.created(&row)
            }
            CrudOp::Patch => {
                let id = self.path_param(&request)?;
                let body: Value = JsonBody.parse(&request)?;
                let row = self.service.patch(self.table, &id, &body).await?;
                response.ok(&row)
            }
            CrudOp::Delete => {
                let id = self.path_param(&request)?;
                self.service.delete(self.table, &id).await?;
                response.no_content()
            }
        }
    }
}

#[async_trait::async_trait]
impl Handler for CrudHandler {
    async fn handle(
        &self,
        request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError> {
        self.authorizer
            .authorize(ApiOperation::GenericCrud, &request)?;
        self.route(request).await
    }
}
