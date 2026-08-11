use std::fs;
use std::path::PathBuf;

/// Returns (and creates if missing) the directory used to store all
/// Cryo Browser user data: settings, session, bookmarks, history, blocklist.
pub fn data_dir() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    let dir = base.join("Cryo-Browser");
    if !dir.exists() {
        let _ = fs::create_dir_all(&dir);
    }
    dir
}

pub fn data_file(name: &str) -> PathBuf {
    data_dir().join(name)
}

pub fn read_json_or_default<T: serde::de::DeserializeOwned + Default>(name: &str) -> T {
    let path = data_file(name);
    match fs::read_to_string(&path) {
        Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
        Err(_) => T::default(),
    }
}

pub fn write_json<T: serde::Serialize>(name: &str, value: &T) {
    let path = data_file(name);
    if let Ok(contents) = serde_json::to_string_pretty(value) {
        let _ = fs::write(path, contents);
    }
}
