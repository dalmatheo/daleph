use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

fn history_path() -> Option<PathBuf> {
    Some(
        dirs::cache_dir()?
            .join("daleph")
            .join("launcher-history.json"),
    )
}

pub fn load_history() -> HashMap<String, u32> {
    let Some(path) = history_path() else {
        return HashMap::new();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn record_launch(id: &str, history: &mut HashMap<String, u32>) {
    let count = history.entry(id.to_string()).or_insert(0);
    *count = count.saturating_add(1);
    if let Some(path) = history_path() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string(history) {
            let _ = fs::write(path, json);
        }
    }
}
