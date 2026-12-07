use std::sync::Arc;

use errors::AppError;

use crate::{ErrorResponse, Handler, Method, RouteTable, Router, RouterBackend};

/// Backend that serves the route table as an axum [`axum::Router`].
#[derive(Debug, Default, Clone, Copy)]
pub struct AxumBackend;

impl AxumBackend {
    /// Creates the backend.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Converts a route table into an axum application.
    pub fn from_table(table: RouteTable) -> axum::Router {
        Self::to_axum(&table.freeze())
    }

    /// Converts a router into an axum application.
    pub fn to_axum(router: &Router) -> axum::Router {
        let mut app = axum::Router::new();
        for route in router.definitions() {
            let handler = Arc::clone(route.handler());
            let method_router = match route.method() {
                Method::Get => axum::routing::get(move |request: axum::extract::Request| {
                    Self::forward(handler, request)
                }),
                Method::Post => axum::routing::post(move |request: axum::extract::Request| {
                    Self::forward(handler, request)
                }),
                Method::Patch => axum::routing::patch(move |request: axum::extract::Request| {
                    Self::forward(handler, request)
                }),
                Method::Put => axum::routing::put(move |request: axum::extract::Request| {
                    Self::forward(handler, request)
                }),
                Method::Delete => axum::routing::delete(move |request: axum::extract::Request| {
                    Self::forward(handler, request)
                }),
            };
            app = app.route(route.path(), method_router);
        }
        app.fallback(Self::fallback)
    }

    /// Buffers an axum request and hands it to the route handler.
    async fn forward(
        handler: Arc<dyn Handler>,
        request: axum::extract::Request,
    ) -> axum::response::Response {
        let (parts, body) = request.into_parts();
        let collected = match axum::body::to_bytes(body, usize::MAX).await {
            Ok(collected) => collected,
            Err(error) => {
                return Self::error(AppError::bad_request(format!(
                    "failed to read request body: {error}"
                )));
            }
        };
        let request = http::Request::from_parts(parts, collected);
        match handler.handle(request).await {
            Ok(response) => {
                let (parts, body) = response.into_parts();
                axum::response::Response::from_parts(parts, axum::body::Body::from(body))
            }
            Err(error) => Self::error(error),
        }
    }

    /// Returns the JSON 404 envelope for unmounted paths.
    async fn fallback(request: axum::extract::Request) -> axum::response::Response {
        let path = request.uri().path().to_owned();
        Self::error(AppError::not_found(format!("no route for {path}")))
    }

    /// Converts an application error into an axum response.
    fn error(error: AppError) -> axum::response::Response {
        let response = ErrorResponse::new(error).into_http();
        let (parts, body) = response.into_parts();
        axum::response::Response::from_parts(parts, axum::body::Body::from(body))
    }
}

#[async_trait::async_trait]
impl RouterBackend for AxumBackend {
    async fn serve(
        self,
        router: Router,
        listener: tokio::net::TcpListener,
    ) -> Result<(), AppError> {
        let app = Self::to_axum(&router);
        axum::serve(listener, app)
            .await
            .map_err(|error| AppError::internal(format!("axum server failed: {error}")))
    }
}
