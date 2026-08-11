//! Tracker/ad blocklist (feature: privacy-mode).

use crate::config::{load_json, path};
use std::fs;
use url::Url;

const DEFAULT_HOSTS: &[&str] = &[
    "doubleclick.net",
    "google-analytics.com",
    "googlesyndication.com",
    "adservice.google.com",
    "facebook.net",
    "scorecardresearch.com",
    "taboola.com",
    "outbrain.com",
    "amazon-adsystem.com",
    "adnxs.com",
    "googletagmanager.com",
];

pub struct Blocklist {
    hosts: Vec<String>,
}

impl Blocklist {
    pub fn load() -> Self {
        let mut hosts: Vec<String> = DEFAULT_HOSTS.iter().map(|s| s.to_string()).collect();
        let custom_path = path("blocklist.txt");
        if custom_path.exists() {
            if let Ok(text) = fs::read_to_string(&custom_path) {
                for line in text.lines() {
                    let line = line.trim();
                    if !line.is_empty() && !line.starts_with('#') {
                        hosts.push(line.to_lowercase());
                    }
                }
            }
        }
        if let Some(extra) = load_json::<Vec<String>>(&path("blocklist.json")) {
            hosts.extend(extra.into_iter().map(|h| h.to_lowercase()));
        }
        hosts.sort_unstable();
        hosts.dedup();
        Self { hosts }
    }

    pub fn is_blocked(&self, url: &str) -> bool {
        let Ok(parsed) = Url::parse(url) else {
            return false;
        };
        let Some(host) = parsed.host_str() else {
            return false;
        };
        let host = host.to_lowercase();
        self.hosts.iter().any(|blocked| {
            host == *blocked || host.ends_with(&format!(".{blocked}"))
        })
    }

    pub fn clone_hosts(&self) -> Vec<String> {
        self.hosts.clone()
    }
}
