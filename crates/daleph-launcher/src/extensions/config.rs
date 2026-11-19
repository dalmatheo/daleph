use crate::web::{default_engines, WebEngine};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct LauncherConfig {
    pub enable_calculator: bool,
    pub enable_clipboard: bool,
    pub enable_web_search: bool,
    pub enable_wallpapers: bool,
    pub calc_prefix: String,
    pub clipboard_prefix: String,
    pub web_prefix: String,
    pub wallpaper_prefix: String,
    pub wallpaper_dir: String,
    pub wallpaper_transition_type: String,
    pub wallpaper_transition_duration: f32,
    pub max_results: usize,
    pub web_engines: Vec<WebEngine>,
    pub extensions: Vec<CustomExtensionConfig>,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            enable_calculator: true,
            enable_clipboard: true,
            enable_web_search: true,
            enable_wallpapers: true,
            calc_prefix: "=".to_string(),
            clipboard_prefix: "cb".to_string(),
            web_prefix: "w".to_string(),
            wallpaper_prefix: "wp".to_string(),
            wallpaper_dir: "~/Pictures/Wallpapers".to_string(),
            wallpaper_transition_type: "fade".to_string(),
            wallpaper_transition_duration: 1.0,
            max_results: 32,
            web_engines: default_engines(),
            extensions: Vec::new(),
        }
    }
}

impl LauncherConfig {
    pub fn default_path() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("daleph").join("launcher.jsonc"))
    }

    pub fn load() -> Self {
        Self::default_path()
            .map(|p| Self::load_from(&p))
            .unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        match json5::from_str(&raw) {
            Ok(cfg) => cfg,
            Err(err) => {
                eprintln!(
                    "daleph-launcher: invalid config at {}: {err}",
                    path.display()
                );
                Self::default()
            }
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CustomExtensionConfig {
    pub id: String,
    pub name: String,
    pub prefix: String,
    #[serde(default)]
    pub badge: Option<String>,
    #[serde(default)]
    pub list_command: Option<String>,
    pub exec_command: String,
    #[serde(default)]
    pub copy_output: bool,
}
