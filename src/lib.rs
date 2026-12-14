//! Kleinanzeigen deal finder: scraper, local AI analysis, SQLite history and an htmx UI.

pub mod ai;
pub mod api;
pub mod app;
pub mod config;
pub mod db;
pub mod error;
pub mod jobs;
pub mod scrape;
pub mod sources;
pub mod state;
pub mod upstream;
pub mod web;
