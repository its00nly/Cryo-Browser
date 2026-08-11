//! Config directory and JSON persistence (used by persistence features).

#[cfg(any(
    feature = "session-restore",
    feature = "bookmarks",
    feature = "history",
    feature = "privacy-mode"
))]
use std::fs;
#[cfg(any(
    feature = "session-restore",
    feature = "bookmarks",
    feature = "history",
    feature = "privacy-mode"
))]
use std::path::{Path, PathBuf};

#[cfg(any(
    feature = "session-restore",
    feature = "bookmarks",
    feature = "history",
    feature = "privacy-mode"
))]
pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Cryo-Browser")
}

#[cfg(any(
    feature = "session-restore",
    feature = "bookmarks",
    feature = "history",
    feature = "privacy-mode"
))]
pub fn ensure_data_dir() -> std::io::Result<PathBuf> {
    let dir = data_dir();
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(any(
    feature = "session-restore",
    feature = "bookmarks",
    feature = "history",
    feature = "privacy-mode"
))]
pub fn load_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let data = fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

#[cfg(any(
    feature = "session-restore",
    feature = "bookmarks",
    feature = "history",
    feature = "privacy-mode"
))]
pub fn save_json<T: serde::Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_string_pretty(value).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, e)
    })?;
    fs::write(path, data)
}

#[cfg(any(
    feature = "session-restore",
    feature = "bookmarks",
    feature = "history",
    feature = "privacy-mode"
))]
pub fn path(name: &str) -> PathBuf {
    data_dir().join(name)
}
