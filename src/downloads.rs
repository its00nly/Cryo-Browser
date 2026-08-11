use std::path::PathBuf;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct DownloadEntry {
    pub filename: String,
    pub url: String,
    pub path: Option<String>,
    pub done: bool,
    pub success: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DownloadStore {
    pub items: Vec<DownloadEntry>,
}

impl DownloadStore {
    pub fn start(&mut self, url: &str, path: &PathBuf) -> usize {
        let filename = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "download".to_string());
        self.items.insert(
            0,
            DownloadEntry {
                filename,
                url: url.to_string(),
                path: Some(path.to_string_lossy().to_string()),
                done: false,
                success: false,
            },
        );
        0
    }

    pub fn complete(&mut self, url: &str, path: Option<PathBuf>, success: bool) {
        if let Some(entry) = self.items.iter_mut().find(|d| d.url == url && !d.done) {
            entry.done = true;
            entry.success = success;
            if let Some(p) = path {
                entry.path = Some(p.to_string_lossy().to_string());
            }
        }
    }
}
