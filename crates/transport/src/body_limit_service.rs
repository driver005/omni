use std::sync::Arc;

use bytes::Bytes;
use errors::{AppError, ErrorKind};
use http::{StatusCode, header};
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use routing::{ErrorResponse, Router};
use tower::Service;

/// Tower service enforcing the request body limit before routing.
#[derive(Clone)]
pub(crate) struct BodyLimitService {
    router: Arc<Router>,
    max_body_bytes: usize,
}

impl BodyLimitService {
    /// Creates a service around a shared router and byte limit.
    pub(crate) fn new(router: Arc<Router>, max_body_bytes: usize) -> Self {
        Self {
            router,
            max_body_bytes,
        }
    }

    /// Checks the declared length, buffers the body within the limit, then dispatches.
    async fn respond(&self, request: http::Request<Incoming>) -> http::Response<Full<Bytes>> {
        if let Some(length) = Self::declared_length(&request)
            && length > self.max_body_bytes as u64
        {
            return self.too_large();
        }

        let (parts, body) = request.into_parts();
        let collected = match Limited::new(body, self.max_body_bytes).collect().await {
            Ok(collected) => collected.to_bytes(),
            Err(error) => {
                if error
                    .downcast_ref::<http_body_util::LengthLimitError>()
                    .is_some()
                {
                    return self.too_large();
                }
                let error = AppError::bad_request(format!("failed to read request body: {error}"));
                return Self::to_hyper(ErrorResponse::new(error).into_http());
            }
        };
        let request = http::Request::from_parts(parts, collected);
        Self::to_hyper(self.router.dispatch(request).await)
    }

    /// Reads a valid `Content-Length` header.
    fn declared_length(request: &http::Request<Incoming>) -> Option<u64> {
        request
            .headers()
            .get(header::CONTENT_LENGTH)?
            .to_str()
            .ok()?
            .parse()
            .ok()
    }

    /// Builds the `413` envelope.
    fn too_large(&self) -> http::Response<Full<Bytes>> {
        let error = AppError::coded(
            ErrorKind::BadRequest,
            "PAYLOAD_TOO_LARGE",
            format!(
                "request body exceeds the {} byte limit",
                self.max_body_bytes
            ),
        );
        let response = ErrorResponse::new(error)
            .with_status(StatusCode::PAYLOAD_TOO_LARGE)
            .into_http();
        Self::to_hyper(response)
    }

    /// Rewraps a buffered response for hyper.
    fn to_hyper(response: http::Response<Bytes>) -> http::Response<Full<Bytes>> {
        let (parts, body) = response.into_parts();
        http::Response::from_parts(parts, Full::new(body))
    }
}

impl Service<http::Request<Incoming>> for BodyLimitService {
    type Response = http::Response<Full<Bytes>>;
    type Error = std::convert::Infallible;
    type Future = std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<Self::Response, Self::Error>> + Send>,
    >;

    fn call(&mut self, request: http::Request<Incoming>) -> Self::Future {
        let service = self.clone();
        Box::pin(async move { Ok(service.respond(request).await) })
    }

    fn poll_ready(
        &mut self,
        _context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        std::task::Poll::Ready(Ok(()))
    }
}
