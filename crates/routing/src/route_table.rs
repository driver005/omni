use std::sync::Arc;

use crate::{Handler, Method, Route, RouteTableBuilder, Router};

/// Ordered collection of routes before they are compiled into a [`Router`].
pub struct RouteTable {
    routes: Vec<Route>,
    principal_header: String,
}

impl RouteTable {
    /// Starts a builder for a new route table.
    #[must_use]
    pub fn builder() -> RouteTableBuilder {
        RouteTableBuilder::new()
    }

    /// Builds a table from routes and the principal header name.
    pub(crate) fn from_parts(routes: Vec<Route>, principal_header: String) -> Self {
        Self {
            routes,
            principal_header,
        }
    }

    /// Consumes the table and returns its routes.
    pub(crate) fn into_routes(self) -> Vec<Route> {
        self.routes
    }

    /// Mounted routes.
    #[must_use]
    pub fn routes(&self) -> &[Route] {
        &self.routes
    }

    /// Appends one route, replacing an existing route with the same method and path.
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

    /// Number of mounted routes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.routes.len()
    }

    /// Whether the table has no routes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.routes.is_empty()
    }

    /// Appends every route from `other`.
    #[must_use]
    pub fn merge(mut self, other: impl Into<RouteTable>) -> Self {
        self.routes.extend(other.into().routes);
        self
    }

    /// Compiles the table into a router.
    #[must_use]
    pub fn freeze(self) -> Router {
        Router::from_routes(self.routes, self.principal_header)
    }
}

impl Default for RouteTable {
    fn default() -> Self {
        Self::from_parts(Vec::new(), "x-principal-id".to_owned())
    }
}
