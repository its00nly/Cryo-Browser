use serde::{Deserialize, Serialize};

use crate::config;

const BOOKMARKS_FILE: &str = "bookmarks.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BookmarkStore {
    pub items: Vec<Bookmark>,
}

impl BookmarkStore {
    pub fn load() -> Self {
        config::read_json_or_default(BOOKMARKS_FILE)
    }

    pub fn save(&self) {
        config::write_json(BOOKMARKS_FILE, self);
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.items.iter().any(|b| b.url == url)
    }

    pub fn toggle(&mut self, title: &str, url: &str) -> bool {
        if let Some(pos) = self.items.iter().position(|b| b.url == url) {
            self.items.remove(pos);
            self.save();
            false
        } else {
            self.items.push(Bookmark {
                title: title.to_string(),
                url: url.to_string(),
            });
            self.save();
            true
        }
    }

    pub fn remove(&mut self, url: &str) {
        self.items.retain(|b| b.url != url);
        self.save();
    }
}
