use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use tower::Service;

use crate::{ErrorResponse, Router};

/// Tower service bridging hyper request bodies into a [`Router`].
#[derive(Clone)]
pub(crate) struct RouterService {
    router: Arc<Router>,
}

impl RouterService {
    /// Creates a service around a shared router.
    pub(crate) fn new(router: Arc<Router>) -> Self {
        Self { router }
    }

    /// Buffers the request body and dispatches it.
    async fn respond(&self, request: http::Request<Incoming>) -> http::Response<Full<Bytes>> {
        let (parts, body) = request.into_parts();
        let collected = match body.collect().await {
            Ok(collected) => collected.to_bytes(),
            Err(error) => {
                let error =
                    errors::AppError::bad_request(format!("failed to read request body: {error}"));
                return Self::to_hyper(ErrorResponse::new(error).into_http());
            }
        };
        let request = http::Request::from_parts(parts, collected);
        Self::to_hyper(self.router.dispatch(request).await)
    }

    /// Rewraps a buffered response for hyper.
    fn to_hyper(response: http::Response<Bytes>) -> http::Response<Full<Bytes>> {
        let (parts, body) = response.into_parts();
        http::Response::from_parts(parts, Full::new(body))
    }
}

impl Service<http::Request<Incoming>> for RouterService {
    type Response = http::Response<Full<Bytes>>;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&mut self, request: http::Request<Incoming>) -> Self::Future {
        let service = self.clone();
        Box::pin(async move { Ok(service.respond(request).await) })
    }

    fn poll_ready(&mut self, _context: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }
}
