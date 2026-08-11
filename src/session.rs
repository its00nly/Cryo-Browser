use serde::{Deserialize, Serialize};

use crate::config;

const SESSION_FILE: &str = "session.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Session {
    pub urls: Vec<String>,
}

impl Session {
    pub fn load() -> Self {
        config::read_json_or_default(SESSION_FILE)
    }

    pub fn save(&self) {
        config::write_json(SESSION_FILE, self);
    }
}
