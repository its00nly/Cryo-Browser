use crate::settings::Theme;

pub const HOME_URL: &str = "cryo://home";

pub fn html(theme: &Theme) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<style>
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; height: 100%; background: {bg}; color: {text}; font-family: 'Segoe UI', Arial, sans-serif; }}
body {{ display: flex; flex-direction: column; align-items: center; justify-content: center; }}
.logo {{ font-size: 40px; font-weight: 700; letter-spacing: 3px; margin-bottom: 28px; }}
form {{ width: 100%; max-width: 560px; }}
input[type="text"] {{ width: 100%; padding: 14px 20px; background: {panel}; border: 1px solid {border}; border-radius: 24px; color: {text}; font-size: 16px; outline: none; }}
input[type="text"]:focus {{ border-color: {accent}; }}
</style>
</head>
<body>
  <div class="logo">CRYO BROWSER</div>
  <form action="https://duckduckgo.com" method="get">
    <input type="text" name="q" placeholder="Search the web..." autofocus autocomplete="off">
  </form>
</body>
</html>"#,
        bg = theme.background,
        panel = theme.panel,
        border = theme.border,
        text = theme.text,
        accent = theme.accent,
    )
}
