use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::error::AppError;
use crate::jobs::ingest::{extract_listing_urls, ingest_urls};
use crate::state::AppState;

/// Email payload forwarded by a mail provider or a local mail agent.
#[derive(Debug, Deserialize)]
pub struct InboundEmail {
    /// Subject line, kept for logging only.
    #[serde(default)]
    pub subject: String,
    /// Plain-text body, including any links.
    pub text: String,
}

/// Ingests Kleinanzeigen links from an inbound email.
///
/// This is the webhook substitute: Kleinanzeigen has no webhook API, but a saved search in a real
/// account sends notification emails. Point an inbound-mail provider (or an IMAP bridge) at this
/// endpoint and the links flow through the same crawl pipeline.
///
/// # Errors
///
/// Returns a bad-request error when the body contains no ad link.
pub async fn email(
    State(state): State<AppState>,
    Json(request): Json<InboundEmail>,
) -> Result<Json<Value>, AppError> {
    let urls = extract_listing_urls(&request.text);
    if urls.is_empty() {
        return Err(AppError::BadRequest(
            "no Kleinanzeigen listing links in the email body".to_owned(),
        ));
    }
    tracing::info!(subject = %request.subject, links = urls.len(), "inbound email");
    let report = ingest_urls(
        state.database(),
        state.scraper(),
        state.analyst().as_ref(),
        &urls,
    )
    .await?;
    Ok(Json(json!({ "links": urls.len(), "report": report })))
}
