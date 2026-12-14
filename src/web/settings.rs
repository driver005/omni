//! Local configuration, crawler and channel status.

use axum::extract::{Path, State};
use axum::response::{Html, IntoResponse, Redirect};
use axum::Form;
use maud::{html, Markup};
use serde::Deserialize;

use crate::db::repo::{Repo, ShopifyStoreRow};
use crate::error::AppError;
use crate::jobs::run_shopify_sync;
use crate::sources::clean_domain;
use crate::state::AppState;

use super::components::status;
use super::format::ago;
use super::layout::{shell, toast};

/// Settings page.
///
/// # Errors
///
/// Returns a storage error when the Shopify store list cannot be read.
pub async fn page(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let stores = Repo::new(state.database()).shopify_stores().await?;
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
            h2 class="display text-xl" { "Weitere Quellen" }
            p class="mt-2 max-w-2xl text-sm text-muted" { "Amazon- und eBay-Suchen laufen über gespeicherte Suchen, Shopify-Shops werden als Katalog synchronisiert. Alle Quellen fließen in dieselben Produkte und Preishistorien." }
            div class="mt-4 grid gap-4 md:grid-cols-2" {
                div class="rounded-xl border border-line p-4" {
                    p class="eyebrow" { "Amazon" }
                    p class="mt-1 text-sm" { "Domain: " (config.sources().amazon_domain()) }
                    p class="mt-1 text-xs text-muted" { "HTML-Suche über den Chrome-Fingerprint." }
                }
                div class="rounded-xl border border-line p-4" {
                    p class="eyebrow" { "eBay" }
                    p class="mt-1 text-sm" {
                        "Marktplatz: " (config.sources().ebay_marketplace())
                        " · "
                        @if config.sources().ebay_client_id().is_some() && config.sources().ebay_client_secret().is_some() {
                            "Browse API"
                        } @else {
                            "HTML-Fallback (EBAY_CLIENT_ID/SECRET für die API)"
                        }
                    }
                }
                div class="rounded-xl border border-line p-4 md:col-span-2" {
                    div class="flex items-center justify-between gap-3" {
                        p class="eyebrow" { "Shopify-Shops" }
                        span class="text-xs text-muted" { (stores.len()) " konfiguriert" }
                    }
                    @if stores.is_empty() {
                        p class="mt-2 text-sm text-muted" { "Noch keine Shops. Füge eine Domain hinzu, deren /products.json erreichbar ist." }
                    } @else {
                        ul class="mt-2 divide-y divide-line" {
                            @for store in &stores {
                                (store_row(store))
                            }
                        }
                    }
                    form method="post" action="/stores" class="mt-4 flex flex-wrap items-end gap-2 border-t border-line pt-4" {
                        label class="flex min-w-[12rem] flex-1 flex-col gap-1 text-xs" {
                            span class="font-medium text-muted" { "Shop-Domain" }
                            input class="input" name="domain" required placeholder="shop.example.com";
                        }
                        label class="flex flex-col gap-1 text-xs" {
                            span class="font-medium text-muted" { "Name (optional)" }
                            input class="input w-40" name="name" placeholder="Beispielshop";
                        }
                        label class="flex flex-col gap-1 text-xs" {
                            span class="font-medium text-muted" { "Intervall" }
                            select class="input w-36" name="interval_seconds" {
                                option value="1800" { "30 Minuten" }
                                option value="3600" selected { "stündlich" }
                                option value="21600" { "alle 6 Stunden" }
                                option value="86400" { "täglich" }
                            }
                        }
                        button type="submit" class="btn-primary h-10" { "Shop hinzufügen" }
                    }
                }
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
    Ok(Html(shell("settings", "Einstellungen", body).into_string()))
}

fn store_row(store: &ShopifyStoreRow) -> Markup {
    html! {
        li class="flex flex-wrap items-center gap-3 py-3" {
            div class="min-w-0 flex-1" {
                p class="flex flex-wrap items-center gap-2 text-sm font-medium" {
                    span { (store.name.clone().unwrap_or_else(|| store.domain.clone())) }
                    @if store.name.is_some() {
                        span class="text-xs font-normal text-muted" { (store.domain) }
                    }
                    @if store.enabled {
                        span class="tag-good" { "aktiv" }
                    } @else {
                        span class="tag-neutral" { "pausiert" }
                    }
                }
                p class="mt-0.5 text-xs text-muted" {
                    "Intervall " (store.interval_seconds / 60) " Min. · "
                    @if let Some(synced) = &store.last_synced_at {
                        "zuletzt " (ago(synced))
                    } @else {
                        "noch nicht synchronisiert"
                    }
                }
            }
            div class="flex items-center gap-1.5" {
                button type="button" class="btn-ghost h-8 text-xs" hx-post=(format!("/stores/{}/sync", store.id)) hx-target="#toast" hx-swap="innerHTML" hx-disabled-elt="this" { "Jetzt syncen" }
                form method="post" action=(format!("/stores/{}/toggle", store.id)) {
                    button type="submit" class="btn-ghost h-8 text-xs" { @if store.enabled { "Pausieren" } @else { "Aktivieren" } }
                }
                form method="post" action=(format!("/stores/{}/remove", store.id)) {
                    button type="submit" class="btn-ghost h-8 text-xs" aria-label=(format!("{} entfernen", store.domain)) { "Entfernen" }
                }
            }
        }
    }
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

/// New Shopify store form.
#[derive(Debug, Deserialize)]
pub struct StoreForm {
    #[serde(default)]
    domain: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default = "default_store_interval")]
    interval_seconds: i64,
}

fn default_store_interval() -> i64 {
    3600
}

/// Adds a Shopify store from the settings form.
///
/// # Errors
///
/// Returns a bad-request error for an invalid domain and a storage error otherwise.
pub async fn add_store(
    State(state): State<AppState>,
    Form(form): Form<StoreForm>,
) -> Result<impl IntoResponse, AppError> {
    let domain = clean_domain(&form.domain)?;
    let name = form
        .name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    Repo::new(state.database())
        .create_shopify_store(&domain, name, form.interval_seconds)
        .await?;
    Ok(Redirect::to("/settings"))
}

/// Flips one Shopify store in the settings list.
///
/// # Errors
///
/// Returns not-found for an unknown id and a storage error otherwise.
pub async fn toggle_store(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    Repo::new(state.database())
        .toggle_shopify_store(&id)
        .await?;
    Ok(Redirect::to("/settings"))
}

/// Removes one Shopify store.
///
/// # Errors
///
/// Returns a storage error when the delete fails.
pub async fn remove_store(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    Repo::new(state.database())
        .remove_shopify_store(&id)
        .await?;
    Ok(Redirect::to("/settings"))
}

/// Syncs one Shopify store now and answers a toast for htmx.
///
/// # Errors
///
/// Returns not-found for an unknown id and a storage error when the touch fails.
pub async fn sync_store(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Html<String>, AppError> {
    let repo = Repo::new(state.database());
    let Some(store) = repo.shopify_store(&id).await? else {
        return Ok(Html(
            toast("bad", &format!("Shop {id} nicht gefunden.")).into_string(),
        ));
    };
    let outcome = run_shopify_sync(
        state.database(),
        state.scraper(),
        state.analyst().as_ref(),
        &store,
        state.config().sources().shopify_max_pages(),
    )
    .await;
    repo.touch_shopify_store(&id).await?;
    let message = match outcome {
        Ok(report) => format!(
            "{}: {} Produkte gelesen, {} neu, {} aktualisiert, {} Fehler.",
            store.domain,
            report.fetched,
            report.inserted,
            report.updated,
            report.errors.len()
        ),
        Err(error) => format!("{}: Sync fehlgeschlagen: {error}", store.domain),
    };
    let kind = if message.contains("0 Fehler") {
        "good"
    } else {
        "bad"
    };
    Ok(Html(toast(kind, &message).into_string()))
}
