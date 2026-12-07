use crate::{Route, RouteMeta};

const DEFAULT_PRINCIPAL_HEADER: &str = "x-principal-id";

/// Frozen route table ready to be served.
///
/// `Router` only stores the mounted routes and the header carrying the authenticated principal
/// id. Matching is delegated to the transport-facing axum application built by
/// [`crate::AxumBackend`].
pub struct Router {
    routes: Vec<Route>,
    principal_header: String,
}

impl Router {
    /// Builds a router from routes and the header carrying the authenticated principal id.
    pub(crate) fn from_routes(routes: Vec<Route>, principal_header: String) -> Self {
        Self {
            routes,
            principal_header,
        }
    }

    /// Lists mounted routes for OpenAPI generation.
    #[must_use]
    pub fn routes(&self) -> Vec<RouteMeta> {
        self.routes
            .iter()
            .map(|route| RouteMeta::new(route.method(), route.path()))
            .collect()
    }

    /// Returns the mounted route definitions, including handlers.
    #[must_use]
    pub fn definitions(&self) -> &[Route] {
        &self.routes
    }

    /// Header used to read the authenticated principal id.
    #[must_use]
    pub fn principal_header(&self) -> &str {
        &self.principal_header
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::from_routes(Vec::new(), DEFAULT_PRINCIPAL_HEADER.to_owned())
    }
}
