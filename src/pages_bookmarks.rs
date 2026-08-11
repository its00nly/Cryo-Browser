use crate::bookmarks::BookmarkStore;
use crate::settings::Theme;

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn bookmarks_page(theme: &Theme, bookmarks: &BookmarkStore) -> String {
    let mut rows = String::new();
    for b in &bookmarks.items {
        rows.push_str(&format!(
            r#"<div class="row"><a class="meta" href="{url}">{title}<div class="url">{url}</div></a></div>"#,
            url = html_escape(&b.url),
            title = html_escape(&b.title),
        ));
    }
    if bookmarks.items.is_empty() {
        rows = r#"<div class="empty">No bookmarks saved yet.</div>"#.to_string();
    }
    format!(
        r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Bookmarks - Cryo Browser</title>
<style>
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; background: {bg}; color: {text}; font-family: 'Segoe UI', Arial, sans-serif; }}
body {{ padding: 24px 40px; }}
h1 {{ font-size: 22px; margin-bottom: 18px; }}
a {{ color: {text}; text-decoration: none; }}
a:hover {{ color: {accent}; }}
.row {{ display: flex; align-items: center; gap: 12px; padding: 8px 10px; border-bottom: 1px solid {border}; }}
.row .meta {{ flex: 1; overflow: hidden; text-overflow: ellipsis; }}
.row .url {{ color: {muted}; font-size: 12px; }}
.empty {{ color: {muted}; padding: 20px 0; }}
</style>
</head>
<body><h1>Bookmarks</h1>{rows}</body>
</html>"#,
        bg = theme.background,
        border = theme.border,
        text = theme.text,
        muted = theme.muted,
        accent = theme.accent,
    )
}
