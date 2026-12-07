use std::sync::Arc;

use routing::RouteTableBuilder;

use crate::crud_handler::CrudHandler;
use crate::crud_op::CrudOp;
use crate::crud_service::CrudService;
use crate::generated_routes::{GeneratedMethod, GeneratedOp, GeneratedRoutes};
use crate::generated_tables::tables;
use crate::{ApiOperation, Authorizer};

/// Mounts generic CRUD routes for every generated table.
///
/// Explicit control-plane and payments routes are excluded so their hand-written handlers keep
/// ownership of those paths.
pub struct CrudRouter;

impl CrudRouter {
    /// Adds generated CRUD routes to a route table builder.
    #[must_use]
    pub fn install(
        mut builder: RouteTableBuilder,
        service: Arc<CrudService>,
        authorizer: Arc<dyn Authorizer>,
    ) -> RouteTableBuilder {
        for route in GeneratedRoutes::new().routes() {
            if Self::excluded(route.table()) {
                continue;
            }
            let Some(operation) = Self::operation(route.op()) else {
                continue;
            };
            let Some(table) = tables().iter().find(|table| table.name == route.table()) else {
                continue;
            };
            builder = builder.add(
                Self::method(route.method()),
                route.path(),
                Arc::new(CrudHandler::new(
                    operation,
                    table,
                    Arc::clone(&service),
                    Arc::clone(&authorizer),
                )),
            );
        }
        builder
    }

    /// Tables whose paths are owned by hand-written handlers.
    #[must_use]
    pub fn excluded(table: &str) -> bool {
        matches!(
            table,
            "messages" | "workflows" | "refunds" | "mandates" | "payouts"
        )
    }

    fn method(method: GeneratedMethod) -> routing::Method {
        match method {
            GeneratedMethod::Get => routing::Method::Get,
            GeneratedMethod::Post => routing::Method::Post,
            GeneratedMethod::Patch => routing::Method::Patch,
            GeneratedMethod::Delete => routing::Method::Delete,
        }
    }

    fn operation(op: GeneratedOp) -> Option<CrudOp> {
        match op {
            GeneratedOp::List => Some(CrudOp::List),
            GeneratedOp::Get => Some(CrudOp::Get),
            GeneratedOp::Create => Some(CrudOp::Create),
            GeneratedOp::Patch => Some(CrudOp::Patch),
            GeneratedOp::Delete => Some(CrudOp::Delete),
            GeneratedOp::Claim | GeneratedOp::Result => None,
        }
    }

    /// Operations the generic router does not mount.
    #[must_use]
    pub fn mounted_operation(operation: ApiOperation) -> bool {
        !matches!(operation, ApiOperation::GenericCrud)
    }
}

#[cfg(test)]
mod tests {
    use crate::crud_router::CrudRouter;
    use crate::generated_routes::{GeneratedOp, GeneratedRoutes};
    use crate::generated_tables::tables;

    #[test]
    fn excludes_hand_written_routes() {
        assert!(CrudRouter::excluded("messages"));
        assert!(CrudRouter::excluded("workflows"));
        assert!(CrudRouter::excluded("refunds"));
        assert!(CrudRouter::excluded("mandates"));
        assert!(CrudRouter::excluded("payouts"));
        assert!(!CrudRouter::excluded("clients"));
    }

    #[test]
    fn every_generated_table_has_metadata_and_routes() {
        let routes = GeneratedRoutes::new().routes();
        for table in tables() {
            assert!(
                table.columns.iter().any(|column| column.primary_key),
                "{} has no primary key",
                table.name
            );
            assert!(
                routes.iter().any(|route| route.table() == table.name),
                "{} has no generated route",
                table.name
            );
        }
    }

    #[test]
    fn crud_operations_cover_the_generated_routes() {
        let routes = GeneratedRoutes::new().routes();
        let ops: Vec<GeneratedOp> = routes.iter().map(|route| route.op()).collect();
        for op in [
            GeneratedOp::List,
            GeneratedOp::Get,
            GeneratedOp::Create,
            GeneratedOp::Patch,
            GeneratedOp::Delete,
        ] {
            assert!(ops.contains(&op), "missing {op:?} route");
        }
    }
}
