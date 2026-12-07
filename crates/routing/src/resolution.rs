use std::sync::Arc;

use crate::{Handler, Method};

/// Result of matching one request path against the route tree.
pub(crate) enum Resolution {
    /// A handler matched the path and method.
    Found(Arc<dyn Handler>),
    /// The path exists but does not accept the requested method.
    MethodNotAllowed(Vec<Method>),
    /// No route matches the path.
    NotFound,
}
