use serde::{Deserialize, Serialize};

use crate::config;

pub const SETTINGS_FILE: &str = "settings.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub background: String,
    pub panel: String,
    pub border: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            name: "dark".into(),
            background: "#1e1e1e".into(),
            panel: "#2b2b2b".into(),
            border: "#3c3c3c".into(),
            text: "#ffffff".into(),
            muted: "#aaaaaa".into(),
            accent: "#555555".into(),
        }
    }
}

impl Theme {
    pub fn light() -> Self {
        Theme {
            name: "light".into(),
            background: "#f4f4f4".into(),
            panel: "#ffffff".into(),
            border: "#dcdcdc".into(),
            text: "#1a1a1a".into(),
            muted: "#666666".into(),
            accent: "#3378ff".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub theme: Theme,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: Theme::default(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        config::read_json_or_default(SETTINGS_FILE)
    }

    pub fn save(&self) {
        config::write_json(SETTINGS_FILE, self);
    }
}
