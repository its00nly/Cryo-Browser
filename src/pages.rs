//! Internal cryo:// pages (feature-gated per page type).

#[cfg(feature = "history")]
use crate::history::HistoryStore;
#[cfg(feature = "bookmarks")]
use crate::bookmarks::BookmarkStore;
use crate::settings::ThemeVars;

pub fn is_internal(url: &str) -> bool {
    url.starts_with("cryo://")
}

pub fn internal_page(url: &str, theme: &dyn ThemeVars) -> Option<String> {
    match url {
        #[cfg(feature = "history")]
        "cryo://history" => Some(history_page(theme)),
        #[cfg(feature = "bookmarks")]
        "cryo://bookmarks" => Some(bookmarks_page(theme)),
        #[cfg(feature = "privacy-mode")]
        u if u.starts_with("cryo://blocked") => {
            let host = u.split("host=").nth(1).unwrap_or("unknown");
            Some(blocked_page(host, theme))
        }
        _ => None,
    }
}

fn page_shell(theme: &dyn ThemeVars, title: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html><html><head><meta charset="utf-8"><title>{title}</title>
<style>
body {{ margin:0; padding:24px; font-family:Arial,sans-serif; background:{bg}; color:{text}; }}
h1 {{ font-size:22px; margin:0 0 16px; }}
table {{ width:100%; border-collapse:collapse; }}
th,td {{ text-align:left; padding:8px 12px; border-bottom:1px solid {border}; }}
th {{ color:{muted}; font-size:12px; text-transform:uppercase; }}
a {{ color:{accent}; text-decoration:none; }}
a:hover {{ text-decoration:underline; }}
.empty {{ color:{muted}; padding:24px 0; }}
</style></head><body>{body}</body></html>"#,
        title = title,
        body = body,
        bg = theme.bg(),
        text = theme.text(),
        border = theme.border(),
        muted = theme.muted(),
        accent = theme.accent(),
    )
}

#[cfg(feature = "history")]
fn history_page(theme: &dyn ThemeVars) -> String {
    let history = HistoryStore::load();
    let mut rows = String::new();
    let mut entries = history.entries.clone();
    entries.sort_by(|a, b| b.visited_at.cmp(&a.visited_at));
    for e in entries.iter().take(500) {
        rows.push_str(&format!(
            "<tr><td><a href=\"{}\">{}</a></td><td style=\"color:{};font-size:12px\">{}</td><td>{}</td></tr>",
            html_escape(&e.url),
            html_escape(&e.title),
            theme.muted(),
            html_escape(&e.url),
            e.visit_count,
        ));
    }
    let body = if rows.is_empty() {
        "<h1>History</h1><p class=\"empty\">No history yet.</p>".to_string()
    } else {
        format!("<h1>History</h1><table><tr><th>Title</th><th>URL</th><th>Visits</th></tr>{rows}</table>")
    };
    page_shell(theme, "History", &body)
}

#[cfg(feature = "bookmarks")]
fn bookmarks_page(theme: &dyn ThemeVars) -> String {
    let bookmarks = BookmarkStore::load();
    let mut rows = String::new();
    for b in &bookmarks.items {
        rows.push_str(&format!(
            "<tr><td><a href=\"{}\">{}</a></td><td style=\"color:{};font-size:12px\">{}</td></tr>",
            html_escape(&b.url),
            html_escape(&b.title),
            theme.muted(),
            html_escape(&b.url),
        ));
    }
    let body = if rows.is_empty() {
        "<h1>Bookmarks</h1><p class=\"empty\">No bookmarks yet. Press Ctrl+D on a page to bookmark it.</p>"
            .to_string()
    } else {
        format!("<h1>Bookmarks</h1><table><tr><th>Title</th><th>URL</th></tr>{rows}</table>")
    };
    page_shell(theme, "Bookmarks", &body)
}

#[cfg(feature = "privacy-mode")]
fn blocked_page(host: &str, theme: &dyn ThemeVars) -> String {
    let body = format!(
        r#"<h1>Blocked</h1>
<p>Cryo blocked a request to <strong>{}</strong>.</p>
<p style="color:{}">This host is on the tracker/ad blocklist.</p>"#,
        html_escape(host),
        theme.muted(),
    );
    page_shell(theme, "Blocked", &body)
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
