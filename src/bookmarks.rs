//! Bookmark storage (feature: bookmarks).

use crate::config::{load_json, path, save_json};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct BookmarkStore {
    pub items: Vec<Bookmark>,
}

impl BookmarkStore {
    pub fn load() -> Self {
        load_json(&path("bookmarks.json")).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = save_json(&path("bookmarks.json"), self);
    }

    pub fn add(&mut self, title: String, url: String) {
        if self.items.iter().any(|b| b.url == url) {
            return;
        }
        self.items.push(Bookmark { title, url });
        self.save();
    }

    pub fn remove(&mut self, url: &str) {
        self.items.retain(|b| b.url != url);
        self.save();
    }

    pub fn contains(&self, url: &str) -> bool {
        self.items.iter().any(|b| b.url == url)
    }
}
