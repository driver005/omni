//! Shared page shell: navigation, theme boot, crawl dialog and toasts.

use maud::{html, Markup, PreEscaped, DOCTYPE};

/// One top-level section of the suite.
pub struct Section {
    /// Stable key used to mark the active link.
    pub key: &'static str,
    /// German label.
    pub label: &'static str,
    /// Absolute path.
    pub href: &'static str,
}

/// Every top-level page, in navigation order.
pub const SECTIONS: &[Section] = &[
    Section {
        key: "dashboard",
        label: "Übersicht",
        href: "/",
    },
    Section {
        key: "products",
        label: "Produkte",
        href: "/products",
    },
    Section {
        key: "listings",
        label: "Anzeigen",
        href: "/listings",
    },
    Section {
        key: "searches",
        label: "Suchen",
        href: "/searches",
    },
    Section {
        key: "notifications",
        label: "Benachrichtigungen",
        href: "/notifications",
    },
    Section {
        key: "settings",
        label: "Einstellungen",
        href: "/settings",
    },
];

/// Full document for one page.
#[must_use]
pub fn shell(active: &str, title: &str, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="de" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) " · Schnäppchen" }
                script { (PreEscaped(THEME_BOOT)) }
                link rel="stylesheet" href="/static/app.css";
                link rel="stylesheet" href="/static/uplot.min.css";
                script src="/static/htmx.min.js" defer {}
                script src="/static/uplot.iife.min.js" defer {}
                script src="/static/app.js" defer {}
            }
            body class="min-h-screen" {
                a href="#main" class="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:z-50 focus:rounded-full focus:bg-surface focus:px-4 focus:py-2 focus:text-sm focus:shadow" { "Zum Inhalt springen" }
                header class="border-b border-line" {
                    div class="mx-auto flex max-w-[1280px] min-w-0 flex-wrap items-center gap-4 px-6 py-4 lg:px-10" {
                        a href="/" class="flex shrink-0 items-baseline gap-2" {
                            span class="display text-2xl tracking-[-0.02em]" { "Schnäppchen" }
                            span class="h-1.5 w-1.5 rounded-full bg-brand" {}
                        }
                        nav class="order-3 -mx-1 flex w-full min-w-0 gap-1 overflow-x-auto pb-1 lg:order-2 lg:mx-0 lg:w-auto lg:flex-1 lg:justify-center lg:overflow-visible lg:pb-0" aria-label="Hauptnavigation" {
                            @for section in SECTIONS {
                                a href=(section.href) class=(nav_class(section.key == active)) { (section.label) }
                            }
                        }
                        div class="order-2 ml-auto flex items-center gap-2 lg:order-3" {
                            a href="/settings" class="hidden items-center gap-2 rounded-full border border-line px-3 py-1.5 text-xs text-muted hover:text-ink sm:inline-flex" title="Crawler-Status" {
                                span class="h-1.5 w-1.5 rounded-full bg-brand" {}
                                "Crawler aktiv"
                            }
                            button type="button" class="btn-primary" data-crawl-open { "Crawl starten" }
                            button type="button" class="btn-ghost h-10 w-10 px-0" data-theme-toggle title="Hell/Dunkel" aria-label="Farbschema wechseln" {
                                svg class="h-4 w-4" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true" {
                                    circle cx="10" cy="10" r="7.25" {}
                                    path d="M10 2.75v14.5" {}
                                    path d="M10 2.75a7.25 7.25 0 0 1 0 14.5z" fill="currentColor" stroke="none" {}
                                }
                            }
                        }
                    }
                }
                main id="main" class="mx-auto max-w-[1280px] px-6 py-8 lg:px-10" {
                    (body)
                }
                footer class="mx-auto flex max-w-[1280px] flex-wrap items-center justify-between gap-2 border-t border-line px-6 py-6 text-xs text-muted lg:px-10" {
                    span { "Lokal · SQLite · keine Cloud" }
                    span { "Kleinanzeigen Deal Finder" }
                }
                dialog id="crawl-dialog" class="w-[min(32rem,92vw)] rounded-2xl border border-line bg-surface p-6 text-ink backdrop:bg-black/40" {
                    form hx-post="/crawl" hx-target="#toast" hx-swap="innerHTML" data-crawl-form {
                        div class="flex items-start justify-between gap-4" {
                            div {
                                p class="eyebrow" { "Manueller Lauf" }
                                h2 class="display mt-1 text-2xl" { "Crawl starten" }
                            }
                            button type="button" class="btn-ghost h-9 w-9 px-0" data-crawl-close aria-label="Schließen" { "✕" }
                        }
                        label class="mt-5 block text-sm font-medium" for="crawl-keywords" { "Suchbegriff" }
                        input id="crawl-keywords" name="keywords" class="input mt-1.5" placeholder="z. B. Sony OLED 55" required;
                        div class="mt-4 grid grid-cols-2 gap-3" {
                            div {
                                label class="block text-sm font-medium" for="crawl-pages" { "Seiten" }
                                select id="crawl-pages" name="max_pages" class="input mt-1.5" {
                                    option value="1" { "1" }
                                    option value="2" { "2" }
                                    option value="3" { "3" }
                                }
                            }
                            div {
                                label class="block text-sm font-medium" for="crawl-category" { "Hinweis" }
                                p class="mt-1.5 text-xs text-muted" { "Ein Lauf hält die Rate von 1 Anfrage pro Sekunde ein." }
                            }
                        }
                        div class="mt-6 flex justify-end gap-2" {
                            button type="button" class="btn-ghost" data-crawl-close { "Abbrechen" }
                            button type="submit" class="btn-primary" { "Starten" }
                        }
                    }
                }
                div id="toast" class="pointer-events-none fixed bottom-6 right-6 z-50 flex w-[min(24rem,90vw)] flex-col gap-2" aria-live="polite" {}
            }
        }
    }
}

/// One toast message, swapped into `#toast`.
#[must_use]
pub fn toast(kind: &str, message: &str) -> Markup {
    let (class, icon) = match kind {
        "good" => ("border-brand bg-brand-soft text-brand-strong", "✓"),
        "bad" => ("border-danger bg-danger-soft text-danger", "!"),
        _ => ("border-line bg-surface text-ink", "·"),
    };
    html! {
        div class=(format!("pointer-events-auto flex items-start gap-3 rounded-xl border px-4 py-3 text-sm shadow-sm {class}")) data-toast {
            span class="font-semibold" { (icon) }
            span { (message) }
        }
    }
}

/// Class list for a navigation link.
#[must_use]
pub fn nav_class(active: bool) -> &'static str {
    if active {
        "nav-link nav-link-active whitespace-nowrap"
    } else {
        "nav-link whitespace-nowrap"
    }
}

const THEME_BOOT: &str = r#"
(() => {
  const stored = localStorage.getItem('theme');
  const dark = stored ? stored === 'dark' : window.matchMedia('(prefers-color-scheme: dark)').matches;
  document.documentElement.classList.toggle('dark', dark);
  if (localStorage.getItem('density') === 'compact') document.documentElement.classList.add('compact');
})();
"#;
