use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct GreeterConfig {
    pub background: Option<String>,
    pub background_dim: f32,
    pub theme: Option<String>,
    pub default_user: Option<String>,
    pub default_session: Option<String>,
    pub keyboard_layouts: Vec<String>,
    pub clock_24h: bool,
    pub show_power_actions: bool,
    pub sessions_dirs: Vec<String>,
    pub state_file: Option<String>,
    pub enable_fingerprint: Option<bool>,
    pub extra_env: HashMap<String, String>,
}

impl Default for GreeterConfig {
    fn default() -> Self {
        Self {
            background: None,
            background_dim: 0.38,
            theme: None,
            default_user: None,
            default_session: None,
            keyboard_layouts: Vec::new(),
            clock_24h: true,
            show_power_actions: true,
            sessions_dirs: vec![
                "/usr/share/wayland-sessions".into(),
                "/usr/share/xsessions".into(),
            ],
            state_file: None,
            enable_fingerprint: None,
            extra_env: HashMap::new(),
        }
    }
}

impl GreeterConfig {
    pub fn load(cli_path: Option<&Path>) -> Self {
        if let Some(path) = cli_path {
            return Self::load_from(path);
        }
        let candidates = [
            PathBuf::from("/etc/daleph/greeter.jsonc"),
            user_config_path(),
        ];
        for path in candidates {
            if path.is_file() {
                return Self::load_from(&path);
            }
        }
        Self::default()
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        json5::from_str::<GreeterConfig>(&raw).unwrap_or_else(|err| {
            eprintln!("daleph-greeter: invalid {}: {err}", path.display());
            Self::default()
        })
    }
}

pub fn resolve_theme_path(cli_theme: Option<&Path>, cfg: &GreeterConfig) -> Option<PathBuf> {
    if let Some(path) = cli_theme {
        return Some(path.to_path_buf());
    }
    if let Some(configured) = cfg
        .theme
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(resolve_path_str(configured));
    }
    let system_theme = PathBuf::from("/etc/daleph/theme.json");
    if system_theme.is_file() {
        return Some(system_theme);
    }
    let user_theme = user_config_dir().join("daleph").join("theme.json");
    user_theme.is_file().then_some(user_theme)
}

pub fn resolve_path_str(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("~/") {
        return home_or_dot().join(rest);
    }
    if trimmed == "~" {
        return home_or_dot();
    }
    PathBuf::from(trimmed)
}

fn user_config_path() -> PathBuf {
    user_config_dir().join("daleph").join("greeter.jsonc")
}

fn user_config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| home_or_dot().join(".config"))
}

fn home_or_dot() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}
