use crate::settings::Theme;

pub fn blocked_page(theme: &Theme, url: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Blocked - Cryo Browser</title>
<style>
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; height: 100%; background: {bg}; color: {text}; font-family: 'Segoe UI', Arial, sans-serif; display: flex; align-items: center; justify-content: center; }}
.card {{ text-align: center; max-width: 480px; padding: 32px; }}
.icon {{ font-size: 40px; margin-bottom: 12px; }}
h1 {{ font-size: 18px; margin: 0 0 8px; }}
p {{ color: {muted}; font-size: 13px; word-break: break-all; }}
</style>
</head>
<body>
  <div class="card">
    <div class="icon">&#128737;</div>
    <h1>Blocked by Privacy Mode</h1>
    <p>{url}</p>
  </div>
</body>
</html>"#,
        bg = theme.background,
        text = theme.text,
        muted = theme.muted,
        url = url,
    )
}
