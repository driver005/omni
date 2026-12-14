//! Local configuration, crawler and channel status.

use axum::extract::State;
use axum::response::Html;
use maud::{html, Markup};

use crate::state::AppState;

use super::components::status;
use super::layout::{shell, toast};

/// Settings page.
pub async fn page(State(state): State<AppState>) -> Html<String> {
    let config = state.config();
    let ai = config.ai();
    let notifications = config.notifications();
    let ntfy = notifications.ntfy_url().is_some();
    let telegram =
        notifications.telegram_bot_token().is_some() && notifications.telegram_chat_id().is_some();
    let body = html! {
        section {
            p class="eyebrow" { "Einstellungen" }
            h1 class="display mt-2 text-4xl" { "Lokal & transparent" }
            p class="mt-2 max-w-xl text-sm text-muted" { "Werte stammen aus der Umgebung und werden beim Start gelesen. Änderungen brauchen einen Neustart." }
        }
        div class="mt-8 grid gap-6 md:grid-cols-2" {
            section class="card p-6" {
                h2 class="display text-xl" { "Crawler" }
                dl class="mt-3 divide-y divide-line text-sm" {
                    (row("Status", status("bg-brand", "aktiv")))
                    (row("Rate", format!("{:.2} Anfragen/Sek.", config.requests_per_second())))
                    (row("Kanäle", if config.proxy().is_some() { "fester Proxy".to_owned() } else if config.free_proxy() { "Free-Proxy-Pool".to_owned() } else { "direkt".to_owned() }))
                    (row("Fingerprint", if config.impersonate().is_empty() { "aus".to_owned() } else { config.impersonate().to_owned() }))
                    (row("Gateway-Pause", format!("{} Blocks / {} s", config.gateway_failures(), config.gateway_pause_secs())))
                }
            }
            section class="card p-6" {
                h2 class="display text-xl" { "Lokale KI" }
                dl class="mt-3 divide-y divide-line text-sm" {
                    (row("Provider", ai.provider().to_owned()))
                    (row("Modell", ai.model().to_owned()))
                    (row("Basis-URL", ai.base_url().to_owned()))
                    (row("Timeout", format!("{} s", ai.timeout_seconds())))
                }
                p class="mt-3 text-xs text-muted" { "Jeder Backend-Fehler fällt auf die deterministische Heuristik zurück." }
            }
            section class="card p-6" {
                h2 class="display text-xl" { "Benachrichtigungen" }
                dl class="mt-3 divide-y divide-line text-sm" {
                    (row("ntfy", if ntfy { status("bg-brand", "konfiguriert") } else { status("bg-line", "nicht gesetzt") }))
                    (row("Telegram", if telegram { status("bg-brand", "konfiguriert") } else { status("bg-line", "nicht gesetzt") }))
                }
            }
            section class="card p-6" {
                h2 class="display text-xl" { "Proxy-Pool" }
                div id="proxy-state" { (proxy_state(&state)) }
                button type="button" class="btn-ghost mt-4 h-9" hx-post="/settings/proxies/refresh" hx-target="#proxy-state" hx-swap="innerHTML" hx-disabled-elt="this" { "Pool aktualisieren" }
                p class="mt-3 text-xs text-muted" { "Community-Proxys sind nicht vertrauenswürdig; der Bot lädt darüber nur öffentliche Seiten." }
            }
        }
        section class="mt-6 card p-6" {
            h2 class="display text-xl" { "Schnittstelle" }
            p class="mt-2 text-sm text-muted" { "Die Anwendung spricht REST unter /api, die 19 Kleinanzeigen-Endpunkte liegen zusätzlich unter /kleinanzeigen. Kein Frontend-Build, keine externen Assets." }
            div class="mt-3 flex flex-wrap gap-2" {
                a href="/api/health" class="chip" { "/api/health" }
                a href="/api/proxies" class="chip" { "/api/proxies" }
                a href="/health" class="chip" { "/health" }
            }
        }
    };
    Html(shell("settings", "Einstellungen", body).into_string())
}

fn row(label: &str, value: impl maud::Render) -> Markup {
    html! {
        div class="flex items-center justify-between gap-4 py-2.5" {
            dt class="text-muted" { (label) }
            dd class="text-right" { (value) }
        }
    }
}

fn proxy_state(state: &AppState) -> Markup {
    let enabled = state.config().free_proxy() && state.config().proxy().is_none();
    let working = state.scraper().pool_size();
    html! {
        dl class="mt-3 divide-y divide-line text-sm" {
            (row("Pool", if enabled { "aktiv" } else { "aus" }))
            (row("Funktionierende Proxys", working.map_or_else(|| "unbekannt".to_owned(), |n| n.to_string())))
            (row("Basis", state.scraper().base().to_owned()))
        }
    }
}

/// Revalidates the proxy pool and returns the status fragment.
///
/// # Errors
///
/// Returns an error when no source could be downloaded and an inner HTML toast on failure.
pub async fn refresh_proxies(State(state): State<AppState>) -> Html<String> {
    match state.scraper().refresh_proxies().await {
        Ok(working) => Html(
            html! {
                (proxy_state(&state))
                (toast("good", &format!("{working} funktionierende Proxys")))
            }
            .into_string(),
        ),
        Err(error) => Html(
            html! {
                (proxy_state(&state))
                (toast("bad", &format!("Proxy-Aktualisierung fehlgeschlagen: {error}")))
            }
            .into_string(),
        ),
    }
}
