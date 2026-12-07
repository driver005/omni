use std::collections::HashMap;
use std::sync::Arc;

use bytes::Bytes;
use errors::{AppError, ErrorKind};
use http::StatusCode;

use crate::{ErrorResponse, Handler, Method, RequestContext, Route, RouteTable, Router};

/// Backend that serves the route table as an axum [`axum::Router`].
///
/// Matching, path parameter extraction and the JSON error envelope are delegated to axum, so the
/// transport crate only has to own the listener, TLS and body limits.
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
    ///
    /// Every mounted path gets one method router so unmatched methods can return the workspace
    /// envelope with the correct `Allow` header, and every other path falls back to the `404`
    /// envelope.
    pub fn to_axum(router: &Router) -> axum::Router {
        let mut app = axum::Router::new();
        for (path, routes) in Self::group_by_path(router) {
            let mut allowed = Vec::with_capacity(routes.len());
            let mut method_router = axum::routing::MethodRouter::new();
            for route in routes {
                allowed.push(route.method());
                method_router = method_router.merge(Self::method_router(
                    route.method(),
                    Arc::clone(route.handler()),
                    router.principal_header(),
                ));
            }
            method_router = method_router.fallback(move |request: axum::extract::Request| {
                let allowed = allowed.clone();
                async move { Self::method_not_allowed(&allowed, request).await }
            });
            app = app.route(&path, method_router);
        }
        app.fallback(Self::not_found)
    }

    /// Rewrites `413 Payload Too Large` responses produced by the transport body limit into the
    /// workspace JSON envelope.
    ///
    /// The transport wraps this application in `tower_http::limit::RequestBodyLimitLayer`; that
    /// layer answers oversized `Content-Length` requests with a plain-text `413` and lets streamed
    /// bodies fail while the handler buffers them. Applying this layer last normalises both paths
    /// to the envelope.
    pub fn with_body_limit_envelope(app: axum::Router, max_body_bytes: usize) -> axum::Router {
        app.layer(axum::middleware::map_response(
            move |response: axum::response::Response| async move {
                if response.status() == StatusCode::PAYLOAD_TOO_LARGE {
                    return Self::too_large(max_body_bytes);
                }
                response
            },
        ))
    }

    /// Builds the `413` envelope for oversized bodies.
    fn too_large(max_body_bytes: usize) -> axum::response::Response {
        let error = AppError::coded(
            ErrorKind::BadRequest,
            "PAYLOAD_TOO_LARGE",
            format!("request body exceeds the {max_body_bytes} byte limit"),
        );
        Self::response(
            ErrorResponse::new(error)
                .with_status(StatusCode::PAYLOAD_TOO_LARGE)
                .into_http(),
        )
    }

    /// Reports whether a body read failed because a configured body limit was exceeded.
    fn is_length_limit(error: &(dyn std::error::Error + 'static)) -> bool {
        let mut current = Some(error);
        while let Some(candidate) = current {
            if candidate.is::<http_body_util::LengthLimitError>() {
                return true;
            }
            current = candidate.source();
        }
        false
    }

    /// Builds the `413` envelope when a streamed body trips a body limit.
    ///
    /// The byte count is unknown at that point; the outer envelope layer replaces the message
    /// with the configured limit.
    fn limit_exceeded() -> axum::response::Response {
        let error = AppError::coded(
            ErrorKind::BadRequest,
            "PAYLOAD_TOO_LARGE",
            "request body exceeds the configured limit".to_owned(),
        );
        Self::response(
            ErrorResponse::new(error)
                .with_status(StatusCode::PAYLOAD_TOO_LARGE)
                .into_http(),
        )
    }

    /// Groups the mounted routes by path template, preserving mount order.
    fn group_by_path(router: &Router) -> Vec<(String, Vec<&Route>)> {
        let mut groups: Vec<(String, Vec<&Route>)> = Vec::new();
        for route in router.definitions() {
            match groups.iter_mut().find(|(path, _)| path == route.path()) {
                Some((_, routes)) => routes.push(route),
                None => groups.push((route.path().to_owned(), vec![route])),
            }
        }
        groups
    }

    /// Builds the axum method router for one mounted method.
    fn method_router(
        method: Method,
        handler: Arc<dyn Handler>,
        principal_header: &str,
    ) -> axum::routing::MethodRouter {
        match method {
            Method::Get => {
                let header = principal_header.to_owned();
                axum::routing::get(
                    move |params: axum::extract::RawPathParams, request: axum::extract::Request| {
                        Self::forward(handler, header, params, request)
                    },
                )
            }
            Method::Post => {
                let header = principal_header.to_owned();
                axum::routing::post(
                    move |params: axum::extract::RawPathParams, request: axum::extract::Request| {
                        Self::forward(handler, header, params, request)
                    },
                )
            }
            Method::Patch => {
                let header = principal_header.to_owned();
                axum::routing::patch(
                    move |params: axum::extract::RawPathParams, request: axum::extract::Request| {
                        Self::forward(handler, header, params, request)
                    },
                )
            }
            Method::Put => {
                let header = principal_header.to_owned();
                axum::routing::put(
                    move |params: axum::extract::RawPathParams, request: axum::extract::Request| {
                        Self::forward(handler, header, params, request)
                    },
                )
            }
            Method::Delete => {
                let header = principal_header.to_owned();
                axum::routing::delete(
                    move |params: axum::extract::RawPathParams, request: axum::extract::Request| {
                        Self::forward(handler, header, params, request)
                    },
                )
            }
        }
    }

    /// Extracts path parameters and the principal, buffers the body, then calls the handler.
    async fn forward(
        handler: Arc<dyn Handler>,
        principal_header: String,
        params: axum::extract::RawPathParams,
        request: axum::extract::Request,
    ) -> axum::response::Response {
        let (mut parts, body) = request.into_parts();
        let collected = match axum::body::to_bytes(body, usize::MAX).await {
            Ok(collected) => collected,
            Err(error) => {
                let error = error.into_inner();
                if Self::is_length_limit(error.as_ref()) {
                    return Self::limit_exceeded();
                }
                return Self::error(AppError::bad_request(format!(
                    "failed to read request body: {error}"
                )));
            }
        };
        let mut extracted = HashMap::new();
        for (name, value) in &params {
            extracted.insert(name.to_owned(), value.to_owned());
        }
        let principal = parts
            .headers
            .get(principal_header.as_str())
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let context =
            RequestContext::new(extracted, parts.headers.clone()).with_principal(principal);
        parts.extensions.insert(context);
        let request = http::Request::from_parts(parts, collected);
        match handler.handle(request).await {
            Ok(response) => Self::response(response),
            Err(error) => Self::error(error),
        }
    }

    /// Returns the JSON `404` envelope for unmounted paths.
    async fn not_found(request: axum::extract::Request) -> axum::response::Response {
        let path = request.uri().path().to_owned();
        Self::error(AppError::not_found(format!("no route for {path}")))
    }

    /// Returns the JSON `405` envelope with the mounted methods in the `Allow` header.
    async fn method_not_allowed(
        allowed: &[Method],
        request: axum::extract::Request,
    ) -> axum::response::Response {
        let path = request.uri().path().to_owned();
        Self::response(ErrorResponse::method_not_allowed(allowed, &path))
    }

    /// Converts a buffered response into an axum response.
    fn response(response: http::Response<Bytes>) -> axum::response::Response {
        let (parts, body) = response.into_parts();
        axum::response::Response::from_parts(parts, axum::body::Body::from(body))
    }

    /// Converts an application error into an axum response carrying the JSON envelope.
    fn error(error: AppError) -> axum::response::Response {
        Self::response(ErrorResponse::new(error).into_http())
    }
}
