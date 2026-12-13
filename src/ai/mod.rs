//! Local AI analysis: extraction, product matching and price estimation.
//!
//! Three providers share one [`PriceAnalyst`] surface: [`LocalServerAnalyst`] for an
//! OpenAI-compatible local server, [`CliAnalyst`] for a local agent CLI and [`HeuristicAnalyst`]
//! for fully offline operation. [`Analyst`] wires the configured provider, caches extractions and
//! falls back to the heuristic when a model fails.

mod analysis;
mod analyst;
mod cache;
mod cli;
mod deal_rating;
mod deal_score;
mod extracted_item;
mod facade;
mod fair_price;
mod heuristic;
mod local_server;
mod prompt;

pub use analysis::Analysis;
pub use analyst::PriceAnalyst;
pub use cli::CliAnalyst;
pub use deal_rating::DealRating;
pub use deal_score::DealScore;
pub use extracted_item::ExtractedItem;
pub use facade::Analyst;
pub use fair_price::FairPrice;
pub use heuristic::HeuristicAnalyst;
pub use local_server::LocalServerAnalyst;
