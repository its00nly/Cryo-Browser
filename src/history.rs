//! Browsing history (feature: history).

use crate::config::{load_json, path, save_json};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

const MAX_ENTRIES: usize = 5000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visited_at: DateTime<Utc>,
    pub visit_count: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct HistoryStore {
    pub entries: Vec<HistoryEntry>,
}

impl HistoryStore {
    pub fn load() -> Self {
        load_json(&path("history.json")).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = save_json(&path("history.json"), self);
    }

    pub fn record(&mut self, url: &str, title: &str) {
        if url.is_empty()
            || url.starts_with("cryo://")
            || url.starts_with("about:")
            || url.starts_with("data:")
        {
            return;
        }
        let now = Utc::now();
        if let Some(entry) = self.entries.iter_mut().find(|e| e.url == url) {
            entry.title = title.to_string();
            entry.visited_at = now;
            entry.visit_count += 1;
        } else {
            self.entries.push(HistoryEntry {
                url: url.to_string(),
                title: title.to_string(),
                visited_at: now,
                visit_count: 1,
            });
        }
        if self.entries.len() > MAX_ENTRIES {
            self.entries.sort_by(|a, b| b.visited_at.cmp(&a.visited_at));
            self.entries.truncate(MAX_ENTRIES);
        }
        self.save();
    }

    pub fn suggest(&self, query: &str, limit: usize) -> Vec<(String, String)> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut scored: Vec<(i64, String, String)> = self
            .entries
            .iter()
            .filter_map(|e| {
                let title_l = e.title.to_lowercase();
                let url_l = e.url.to_lowercase();
                let mut score = 0i64;
                if title_l.starts_with(&q) {
                    score += 100;
                } else if title_l.contains(&q) {
                    score += 50;
                }
                if url_l.contains(&q) {
                    score += 30;
                }
                if score > 0 {
                    score += i64::from(e.visit_count.min(100));
                    Some((score, e.title.clone(), e.url.clone()))
                } else {
                    None
                }
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored
            .into_iter()
            .take(limit)
            .map(|(_, t, u)| (t, u))
            .collect()
    }
}
