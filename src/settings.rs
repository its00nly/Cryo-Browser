//! User settings and session (feature-gated fields use serde defaults).

use serde::{Deserialize, Serialize};

#[cfg(feature = "session-restore")]
use crate::config::{load_json, path, save_json};

#[cfg(feature = "theming")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeId {
    CryoDark,
    Amoled,
    Light,
}

#[cfg(feature = "theming")]
impl Default for ThemeId {
    fn default() -> Self {
        Self::CryoDark
    }
}

#[cfg(feature = "theming")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub bg: String,
    pub surface: String,
    pub surface2: String,
    pub text: String,
    pub muted: String,
    pub border: String,
    pub accent: String,
    pub tab_bg: String,
    pub tab_active: String,
    pub input_bg: String,
    pub private: String,
}

#[cfg(feature = "theming")]
impl ThemeId {
    pub fn colors(&self, accent: &str) -> ThemeColors {
        match self {
            ThemeId::CryoDark => ThemeColors {
                bg: "#1e1e1e".into(),
                surface: "#252525".into(),
                surface2: "#2b2b2b".into(),
                text: "#ffffff".into(),
                muted: "#aaaaaa".into(),
                border: "#333333".into(),
                accent: accent.to_string(),
                tab_bg: "#2b2b2b".into(),
                tab_active: "#1e1e1e".into(),
                input_bg: "#2b2b2b".into(),
                private: "#3d2a5c".into(),
            },
            ThemeId::Amoled => ThemeColors {
                bg: "#000000".into(),
                surface: "#0a0a0a".into(),
                surface2: "#141414".into(),
                text: "#f0f0f0".into(),
                muted: "#888888".into(),
                border: "#222222".into(),
                accent: accent.to_string(),
                tab_bg: "#141414".into(),
                tab_active: "#000000".into(),
                input_bg: "#141414".into(),
                private: "#2a1a40".into(),
            },
            ThemeId::Light => ThemeColors {
                bg: "#f5f5f5".into(),
                surface: "#ebebeb".into(),
                surface2: "#ffffff".into(),
                text: "#1a1a1a".into(),
                muted: "#666666".into(),
                border: "#cccccc".into(),
                accent: accent.to_string(),
                tab_bg: "#e0e0e0".into(),
                tab_active: "#f5f5f5".into(),
                input_bg: "#ffffff".into(),
                private: "#e8dff5".into(),
            },
        }
    }
}

#[cfg(feature = "theming")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickLink {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[cfg(feature = "session-restore")]
    #[serde(default = "default_true")]
    pub restore_session: bool,
    #[cfg(feature = "session-restore")]
    #[serde(default)]
    pub window_width: f64,
    #[cfg(feature = "session-restore")]
    #[serde(default)]
    pub window_height: f64,
    #[cfg(feature = "bookmarks")]
    #[serde(default = "default_true")]
    pub show_bookmarks_bar: bool,
    #[cfg(feature = "privacy-mode")]
    #[serde(default = "default_true")]
    pub block_trackers: bool,
    #[cfg(feature = "theming")]
    #[serde(default)]
    pub theme: ThemeId,
    #[cfg(feature = "theming")]
    #[serde(default = "default_accent")]
    pub accent: String,
    #[cfg(feature = "theming")]
    #[serde(default = "default_search")]
    pub search_engine: String,
    #[cfg(feature = "theming")]
    #[serde(default = "default_quick_links")]
    pub quick_links: Vec<QuickLink>,
}

fn default_true() -> bool {
    true
}

#[cfg(feature = "theming")]
fn default_accent() -> String {
    "#5a9fd4".into()
}

#[cfg(feature = "theming")]
fn default_search() -> String {
    "https://duckduckgo.com/?q={query}".into()
}

#[cfg(feature = "theming")]
fn default_quick_links() -> Vec<QuickLink> {
    vec![
        QuickLink {
            title: "DuckDuckGo".into(),
            url: "https://duckduckgo.com".into(),
        },
        QuickLink {
            title: "GitHub".into(),
            url: "https://github.com".into(),
        },
    ]
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            #[cfg(feature = "session-restore")]
            restore_session: true,
            #[cfg(feature = "session-restore")]
            window_width: 1000.0,
            #[cfg(feature = "session-restore")]
            window_height: 700.0,
            #[cfg(feature = "bookmarks")]
            show_bookmarks_bar: true,
            #[cfg(feature = "privacy-mode")]
            block_trackers: true,
            #[cfg(feature = "theming")]
            theme: ThemeId::CryoDark,
            #[cfg(feature = "theming")]
            accent: default_accent(),
            #[cfg(feature = "theming")]
            search_engine: default_search(),
            #[cfg(feature = "theming")]
            quick_links: default_quick_links(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        #[cfg(any(
            feature = "session-restore",
            feature = "bookmarks",
            feature = "theming",
            feature = "privacy-mode"
        ))]
        {
            if let Some(s) = load_json(&path("settings.json")) {
                return s;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        #[cfg(any(
            feature = "session-restore",
            feature = "bookmarks",
            feature = "theming",
            feature = "privacy-mode"
        ))]
        {
            let _ = save_json(&path("settings.json"), self);
        }
    }

    #[cfg(feature = "theming")]
    pub fn theme_colors(&self) -> ThemeColors {
        self.theme.colors(&self.accent)
    }

    #[cfg(feature = "theming")]
    pub fn search_url(&self, query: &str) -> String {
        self.search_engine.replace("{query}", &urlencoding(query))
    }

    #[cfg(not(feature = "theming"))]
    pub fn search_url(&self, query: &str) -> String {
        let _ = self;
        format!("https://duckduckgo.com/?q={}", urlencoding(query))
    }
}

#[cfg(feature = "session-restore")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionTab {
    pub url: String,
    pub title: String,
    #[cfg(feature = "privacy-mode")]
    #[serde(default)]
    pub private: bool,
}

#[cfg(feature = "session-restore")]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Session {
    pub tabs: Vec<SessionTab>,
    pub active: usize,
}

#[cfg(feature = "session-restore")]
impl Session {
    pub fn load() -> Self {
        load_json(&path("session.json")).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = save_json(&path("session.json"), self);
    }
}

fn urlencoding(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Default theme colors when `theming` feature is disabled.
pub fn default_theme_colors() -> DefaultTheme {
    DefaultTheme
}

pub struct DefaultTheme;

impl DefaultTheme {
    pub fn bg(&self) -> &'static str {
        "#1e1e1e"
    }
    pub fn surface(&self) -> &'static str {
        "#252525"
    }
    pub fn surface2(&self) -> &'static str {
        "#2b2b2b"
    }
    pub fn text(&self) -> &'static str {
        "#ffffff"
    }
    pub fn muted(&self) -> &'static str {
        "#aaaaaa"
    }
    pub fn border(&self) -> &'static str {
        "#333333"
    }
    pub fn accent(&self) -> &'static str {
        "#5a9fd4"
    }
    pub fn tab_bg(&self) -> &'static str {
        "#2b2b2b"
    }
    pub fn tab_active(&self) -> &'static str {
        "#1e1e1e"
    }
    pub fn input_bg(&self) -> &'static str {
        "#2b2b2b"
    }
    pub fn private_color(&self) -> &'static str {
        "#3d2a5c"
    }
}

#[cfg(feature = "theming")]
pub type ChromeTheme<'a> = ThemeColors;

#[cfg(not(feature = "theming"))]
pub type ChromeTheme<'a> = DefaultTheme;

pub fn chrome_theme(settings: &Settings) -> ChromeTheme<'_> {
    #[cfg(feature = "theming")]
    {
        settings.theme_colors()
    }
    #[cfg(not(feature = "theming"))]
    {
        default_theme_colors()
    }
}

pub fn theme_bg(settings: &Settings) -> (u8, u8, u8, u8) {
    #[cfg(feature = "theming")]
    let hex = settings.theme_colors().bg;
    #[cfg(not(feature = "theming"))]
    let hex = String::from("#1e1e1e");
    hex_to_rgba(&hex).unwrap_or((0x1e, 0x1e, 0x1e, 0xff))
}

fn hex_to_rgba(hex: &str) -> Option<(u8, u8, u8, u8)> {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        Some((r, g, b, 0xff))
    } else {
        None
    }
}

// Trait-like accessors for chrome template (works with ThemeColors or DefaultTheme)
pub trait ThemeVars {
    fn bg(&self) -> &str;
    fn surface(&self) -> &str;
    fn surface2(&self) -> &str;
    fn text(&self) -> &str;
    fn muted(&self) -> &str;
    fn border(&self) -> &str;
    fn accent(&self) -> &str;
    fn tab_bg(&self) -> &str;
    fn tab_active(&self) -> &str;
    fn input_bg(&self) -> &str;
    fn private_color(&self) -> &str;
}

#[cfg(feature = "theming")]
impl ThemeVars for ThemeColors {
    fn bg(&self) -> &str {
        &self.bg
    }
    fn surface(&self) -> &str {
        &self.surface
    }
    fn surface2(&self) -> &str {
        &self.surface2
    }
    fn text(&self) -> &str {
        &self.text
    }
    fn muted(&self) -> &str {
        &self.muted
    }
    fn border(&self) -> &str {
        &self.border
    }
    fn accent(&self) -> &str {
        &self.accent
    }
    fn tab_bg(&self) -> &str {
        &self.tab_bg
    }
    fn tab_active(&self) -> &str {
        &self.tab_active
    }
    fn input_bg(&self) -> &str {
        &self.input_bg
    }
    fn private_color(&self) -> &str {
        &self.private
    }
}

impl ThemeVars for DefaultTheme {
    fn bg(&self) -> &str {
        self.bg()
    }
    fn surface(&self) -> &str {
        self.surface()
    }
    fn surface2(&self) -> &str {
        self.surface2()
    }
    fn text(&self) -> &str {
        self.text()
    }
    fn muted(&self) -> &str {
        self.muted()
    }
    fn border(&self) -> &str {
        self.border()
    }
    fn accent(&self) -> &str {
        self.accent()
    }
    fn tab_bg(&self) -> &str {
        self.tab_bg()
    }
    fn tab_active(&self) -> &str {
        self.tab_active()
    }
    fn input_bg(&self) -> &str {
        self.input_bg()
    }
    fn private_color(&self) -> &str {
        self.private_color()
    }
}

#[cfg(feature = "theming")]
impl ThemeVars for &ThemeColors {
    fn bg(&self) -> &str {
        &self.bg
    }
    fn surface(&self) -> &str {
        &self.surface
    }
    fn surface2(&self) -> &str {
        &self.surface2
    }
    fn text(&self) -> &str {
        &self.text
    }
    fn muted(&self) -> &str {
        &self.muted
    }
    fn border(&self) -> &str {
        &self.border
    }
    fn accent(&self) -> &str {
        &self.accent
    }
    fn tab_bg(&self) -> &str {
        &self.tab_bg
    }
    fn tab_active(&self) -> &str {
        &self.tab_active
    }
    fn input_bg(&self) -> &str {
        &self.input_bg
    }
    fn private_color(&self) -> &str {
        &self.private
    }
}
