//! New-tab homepage.

use crate::settings::{Settings, ThemeVars};

pub fn homepage_html(settings: &Settings) -> String {
    let theme = ThemeAdapter { settings };
    #[cfg(feature = "theming")]
    let links: String = settings
        .quick_links
        .iter()
        .map(|l| {
            format!(
                r#"<a href="{}">{}</a>"#,
                html_escape(&l.url),
                html_escape(&l.title)
            )
        })
        .collect();

    #[cfg(not(feature = "theming"))]
    let _links = "";

    #[cfg(feature = "theming")]
    let clock_block = r#"<div class="clock" id="clock"></div>
  <script>function tick(){const el=document.getElementById('clock');if(el)el.textContent=new Date().toLocaleString();}tick();setInterval(tick,1000);</script>"#;

    #[cfg(not(feature = "theming"))]
    let clock_block = "";

    #[cfg(feature = "theming")]
    let links_block = if links.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="links">{links}</div>"#)
    };

    #[cfg(not(feature = "theming"))]
    let links_block = String::new();

    format!(
        r#"<!DOCTYPE html>
<html><head><meta charset="utf-8"><style>
html,body{{height:100%;margin:0;background:{bg};color:{text};font-family:Arial,sans-serif}}
body{{display:flex;flex-direction:column;justify-content:center;align-items:center;overflow:hidden}}
.logo{{font-size:38px;font-weight:bold;margin-bottom:8px;letter-spacing:2px}}
.clock{{font-size:14px;color:{muted};margin-bottom:24px}}
form{{width:100%;max-width:550px;padding:0 16px;box-sizing:border-box}}
input[type=text]{{width:100%;padding:14px 20px;background:{input_bg};border:1px solid {border};
border-radius:24px;color:{text};font-size:16px;outline:none;box-sizing:border-box}}
input:focus{{border-color:{accent}}}
.links{{display:flex;flex-wrap:wrap;gap:10px;justify-content:center;max-width:600px;margin-top:28px;padding:0 16px}}
.links a{{background:{surface2};border:1px solid {border};color:{text};padding:8px 16px;
border-radius:16px;text-decoration:none;font-size:13px}}
</style></head><body>
<div class="logo">CRYO BROWSER</div>
{clock_block}
<form action="https://duckduckgo.com" method="get">
<input type="text" name="q" placeholder="Search the web..." autofocus autocomplete="off"></form>
{links_block}
</body></html>"#,
        bg = theme.bg(),
        text = theme.text(),
        muted = theme.muted(),
        input_bg = theme.input_bg(),
        border = theme.border(),
        accent = theme.accent(),
        surface2 = theme.surface2(),
        clock_block = clock_block,
        links_block = links_block,
    )
}

struct ThemeAdapter<'a> {
    settings: &'a Settings,
}

impl ThemeVars for ThemeAdapter<'_> {
    fn bg(&self) -> &str {
        #[cfg(feature = "theming")]
        {
            // ThemeColors lives on settings; leak for stable ref in sync HTML build.
            return Box::leak(self.settings.theme_colors().bg.clone().into_boxed_str());
        }
        #[cfg(not(feature = "theming"))]
        {
            "#1e1e1e"
        }
    }
    fn surface(&self) -> &str {
        "#252525"
    }
    fn surface2(&self) -> &str {
        #[cfg(feature = "theming")]
        {
            return Box::leak(self.settings.theme_colors().surface2.clone().into_boxed_str());
        }
        #[cfg(not(feature = "theming"))]
        {
            "#2b2b2b"
        }
    }
    fn text(&self) -> &str {
        "#ffffff"
    }
    fn muted(&self) -> &str {
        "#aaaaaa"
    }
    fn border(&self) -> &str {
        "#3c3c3c"
    }
    fn accent(&self) -> &str {
        "#555555"
    }
    fn tab_bg(&self) -> &str {
        "#2b2b2b"
    }
    fn tab_active(&self) -> &str {
        "#1e1e1e"
    }
    fn input_bg(&self) -> &str {
        "#2b2b2b"
    }
    fn private_color(&self) -> &str {
        "#3d2a5c"
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
