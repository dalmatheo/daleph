use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct GreeterState {
    pub last_user: Option<String>,
    pub last_session: Option<String>,
    pub user_sessions: HashMap<String, String>,
}

impl GreeterState {
    pub fn resolve_path(configured: Option<&str>) -> PathBuf {
        if let Some(raw) = configured.map(str::trim).filter(|s| !s.is_empty()) {
            return crate::config::resolve_path_str(raw);
        }
        let sys_cache = PathBuf::from("/var/cache/daleph-greeter");
        if sys_cache.is_dir() {
            return sys_cache.join("state.json");
        }
        dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("daleph-greeter")
            .join("state.json")
    }

    pub fn load(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        let Some(parent) = path.parent() else {
            return;
        };
        let _ = fs::create_dir_all(parent);
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn session_for_user(&self, username: &str) -> Option<&str> {
        let trimmed = username.trim();
        if !trimmed.is_empty() {
            if let Some(sess) = self.user_sessions.get(trimmed) {
                return Some(sess.as_str());
            }
        }
        self.last_session.as_deref()
    }

    pub fn record_login(&mut self, username: &str, session: &str) {
        let trimmed = username.trim();
        if !trimmed.is_empty() {
            self.last_user = Some(trimmed.to_string());
            self.user_sessions
                .insert(trimmed.to_string(), session.to_string());
        }
        self.last_session = Some(session.to_string());
    }
}
