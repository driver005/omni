//! Small maud building blocks shared by the suite pages.

use maud::{html, Markup};

/// Formatting helpers for prices and timestamps.
pub use super::format::price;

/// Deal-rating badge derived from the price/median score.
#[must_use]
pub fn rating(score: Option<f64>) -> Markup {
    match score {
        Some(score) if score <= 0.7 => html! { span class="tag-good" { "↓ Sehr gut" } },
        Some(score) if score <= 0.9 => html! { span class="tag-fair" { "≈ Fair" } },
        Some(_) => html! { span class="tag-high" { "↑ Zu teuer" } },
        None => html! { span class="tag-neutral" { "Keine Analyse" } },
    }
}

/// One KPI block without a card border.
#[must_use]
pub fn kpi(label: &str, value: impl std::fmt::Display, note: &str) -> Markup {
    html! {
        div class="flex flex-col justify-between gap-3 py-2" {
            div {
                p class="kpi-label" { (label) }
                p class="kpi-value" { (value) }
            }
            p class="text-xs text-muted" { (note) }
        }
    }
}

/// Empty state with an optional call to action.
#[must_use]
pub fn empty(title: &str, text: &str, action: Option<(&str, &str)>) -> Markup {
    html! {
        div class="flex flex-col items-start gap-3 rounded-xl border border-dashed border-line px-6 py-10" {
            p class="display text-xl" { (title) }
            p class="max-w-prose text-sm text-muted" { (text) }
            @if let Some((href, label)) = action {
                a href=(href) class="btn-ghost mt-1" { (label) }
            }
        }
    }
}

/// A product thumbnail placeholder with the product initials.
#[must_use]
pub fn thumb(name: &str, image: Option<&str>) -> Markup {
    match image {
        Some(url) if !url.is_empty() => html! {
            img src=(url) alt="" loading="lazy" referrerpolicy="no-referrer" class="h-12 w-12 shrink-0 rounded-lg border border-line object-cover";
        },
        _ => {
            let initials: String = name
                .split_whitespace()
                .filter_map(|word| word.chars().next())
                .take(2)
                .collect::<String>()
                .to_uppercase();
            html! {
                div class="flex h-12 w-12 shrink-0 items-center justify-center rounded-lg border border-line bg-paper text-xs font-semibold text-muted" aria-hidden="true" { (initials) }
            }
        }
    }
}

/// Role/status pill used on settings and search rows.
#[must_use]
pub fn status(dot_class: &str, label: &str) -> Markup {
    html! {
        span class="inline-flex items-center gap-2 text-sm text-ink" {
            span class=(format!("h-1.5 w-1.5 rounded-full {dot_class}")) {}
            (label)
        }
    }
}

/// Inline price sparkline; fewer than two points render a flat muted line.
#[must_use]
pub fn sparkline(series: &[i64]) -> Markup {
    let points = if series.len() < 2 {
        "0,14 100,14".to_owned()
    } else {
        let min = *series.iter().min().unwrap_or(&0);
        let max = *series.iter().max().unwrap_or(&0);
        let span = (max - min).max(1) as f64;
        series
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let x = index as f64 / (series.len() - 1) as f64 * 100.0;
                let y = 24.0 - ((value - min) as f64 / span) * 20.0;
                format!("{x:.1},{y:.1}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    html! {
        svg class="h-7 w-24 text-brand" viewBox="0 0 100 28" fill="none" preserveAspectRatio="none" aria-hidden="true" {
            polyline points=(points) stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round";
        }
    }
}
