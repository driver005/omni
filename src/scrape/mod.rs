//! Kleinanzeigen HTTP scraping: rate-limited client and HTML parsers.

mod client;
pub mod model;
mod parser;

pub use client::ScrapeClient;
pub use model::{Attribute, ListingCard, ListingDetail, SearchPage, SearchQuery, Seller};
pub use parser::{price_cents, Parser};
