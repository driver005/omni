use std::sync::Arc;

use crate::{Handler, Method, Route, RouteTable, Router};

/// Fluent entry point for mounting routes.
pub struct RouteTableBuilder {
    routes: Vec<Route>,
    principal_header: String,
}

impl RouteTableBuilder {
    /// Creates an empty builder using `x-principal-id` for the authenticated principal.
    #[must_use]
    pub fn new() -> Self {
        Self {
            routes: Vec::new(),
            principal_header: "x-principal-id".to_owned(),
        }
    }

    /// Mounts one method/path pair.
    ///
    /// Mounting the same method and path twice replaces the earlier handler.
    #[must_use]
    pub fn add(
        mut self,
        method: Method,
        path: impl Into<String>,
        handler: Arc<dyn Handler>,
    ) -> Self {
        let route = Route::new(method, path, handler);
        self.routes
            .retain(|existing| !(existing.method() == method && existing.path() == route.path()));
        self.routes.push(route);
        self
    }

    /// Appends every route from an existing table or builder.
    #[must_use]
    pub fn merge(mut self, other: impl Into<RouteTable>) -> Self {
        self.routes.extend(other.into().into_routes());
        self
    }

    /// Chooses the header that carries the authenticated principal id.
    #[must_use]
    pub fn with_principal_header(mut self, header: impl Into<String>) -> Self {
        self.principal_header = header.into();
        self
    }

    /// Produces the intermediate route table.
    #[must_use]
    pub fn build(self) -> RouteTable {
        RouteTable::from_parts(self.routes, self.principal_header)
    }

    /// Compiles the mounted routes into a router.
    #[must_use]
    pub fn freeze(self) -> Router {
        self.build().freeze()
    }
}

impl Default for RouteTableBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl From<RouteTableBuilder> for RouteTable {
    fn from(builder: RouteTableBuilder) -> Self {
        builder.build()
    }
}
