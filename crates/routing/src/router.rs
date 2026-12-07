use std::collections::HashMap;
use std::sync::Arc;

use bytes::Bytes;
use errors::AppError;

use crate::resolution::Resolution;
use crate::route_node::RouteNode;
use crate::{ErrorResponse, Method, RequestContext, Route, RouteMeta};

const DEFAULT_PRINCIPAL_HEADER: &str = "x-principal-id";

/// Frozen route table with a compiled segment tree.
///
/// `Router` performs the matching itself. Backends only decide how bytes arrive and leave.
pub struct Router {
    routes: Vec<Route>,
    root: RouteNode,
    principal_header: String,
}

impl Router {
    /// Builds a router from routes and the header carrying the authenticated principal id.
    pub(crate) fn from_routes(routes: Vec<Route>, principal_header: String) -> Self {
        let mut root = RouteNode::new();
        for route in &routes {
            let segments: Vec<&str> = route
                .path()
                .trim_matches('/')
                .split('/')
                .filter(|segment| !segment.is_empty())
                .collect();
            root.insert(route.method(), &segments, Arc::clone(route.handler()));
        }
        Self {
            routes,
            root,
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

    /// Matches and dispatches one fully buffered request.
    ///
    /// Handler failures, unknown paths and method mismatches are converted into the workspace
    /// JSON error envelope. This method never panics on request input.
    pub async fn dispatch(&self, mut request: http::Request<Bytes>) -> http::Response<Bytes> {
        let path = request.uri().path().to_owned();
        let segments: Vec<&str> = path
            .trim_matches('/')
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();

        let mut params = HashMap::new();
        let resolution = self.root.resolve(
            Method::from_http(request.method()),
            &segments,
            0,
            &mut params,
        );

        match resolution {
            Resolution::Found(handler) => {
                let principal = request
                    .headers()
                    .get(self.principal_header.as_str())
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned);
                let context = RequestContext::new(params, request.headers().clone())
                    .with_principal(principal);
                request.extensions_mut().insert(context);
                match handler.handle(request).await {
                    Ok(response) => response,
                    Err(error) => ErrorResponse::new(error).into_http(),
                }
            }
            Resolution::MethodNotAllowed(methods) => {
                ErrorResponse::method_not_allowed(&methods, &path)
            }
            Resolution::NotFound => ErrorResponse::new(AppError::not_found(format!(
                "no route for {} {path}",
                request.method()
            )))
            .into_http(),
        }
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::from_routes(Vec::new(), DEFAULT_PRINCIPAL_HEADER.to_owned())
    }
}
