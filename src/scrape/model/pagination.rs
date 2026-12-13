use serde::Serialize;

/// Highest number of results the site serves for one search.
const WINDOW: i64 = 10_000;

/// Pagination block shared by the listing list endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pagination {
    /// One-based page number.
    pub page: u32,
    /// Results per page.
    pub items_per_page: u32,
    /// Reachable pages.
    pub total_pages: u32,
    /// Total result count when the page states it.
    pub total_count: i64,
}

impl Pagination {
    /// Builds the block from the requested page and the parsed total.
    #[must_use]
    pub fn new(page: u32, page_size: u32, total: Option<i64>) -> Self {
        let total_count = total.unwrap_or(0);
        let reachable = total_count.clamp(0, WINDOW);
        let items_per_page = page_size.max(1);
        let total_pages = u32::try_from(reachable)
            .unwrap_or(u32::MAX)
            .div_ceil(items_per_page);
        Self {
            page: page.max(1),
            items_per_page,
            total_pages,
            total_count,
        }
    }
}
