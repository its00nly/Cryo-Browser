//! Download manager (feature: download-manager).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    Downloading,
    Complete,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub id: usize,
    pub url: String,
    pub filename: String,
    pub path: Option<PathBuf>,
    pub status: DownloadStatus,
    pub started_at: DateTime<Utc>,
}

#[derive(Debug, Default)]
pub struct DownloadManager {
    pub items: Vec<DownloadEntry>,
    next_id: usize,
}

impl DownloadManager {
    pub fn start(&mut self, url: String, filename: String, path: PathBuf) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.items.insert(
            0,
            DownloadEntry {
                id,
                url,
                filename,
                path: Some(path),
                status: DownloadStatus::Downloading,
                started_at: Utc::now(),
            },
        );
        id
    }

    pub fn complete(&mut self, url: &str, path: Option<PathBuf>, success: bool) {
        if let Some(entry) = self
            .items
            .iter_mut()
            .find(|e| e.url == url && e.status == DownloadStatus::Downloading)
        {
            entry.status = if success {
                DownloadStatus::Complete
            } else {
                DownloadStatus::Failed
            };
            if path.is_some() {
                entry.path = path;
            }
        }
    }
}
