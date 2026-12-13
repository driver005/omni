//! Kleinanzeigen HTTP scraping.

mod client;
mod parser;

pub use client::ScrapeClient;
pub use parser::{Listing, SearchPage};
