/// Status-only HTTP response returned by an [`HttpTransport`].
///
/// Merchant delivery decisions depend on the status code alone, so the body is discarded.
/// Keeping the response this small also makes the trait trivial to fake in tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpResponse {
    status: u16,
}

impl HttpResponse {
    /// Creates a response from an HTTP status code.
    #[must_use]
    pub fn new(status: u16) -> Self {
        Self { status }
    }

    /// The HTTP status code.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status
    }

    /// Whether the status is in the 2xx range.
    #[must_use]
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}
