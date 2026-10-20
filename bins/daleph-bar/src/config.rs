use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeekStart {
    #[default]
    Auto,
    Monday,
    Sunday,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct BarConfig {
    pub left: Vec<String>,
    pub center: Vec<String>,
    pub right: Vec<String>,
    pub monitor: Option<String>,
    pub monitor_id: u32,
    pub workspaces_per_monitor: u32,
    pub split_workspaces: bool,
    pub week_start: WeekStart,
    pub notification_timeout_ms: u32,
}

impl Default for BarConfig {
    fn default() -> Self {
        Self {
            left: vec!["workspaces".into()],
            center: vec!["clock".into()],
            right: vec!["system".into(), "tray".into()],
            monitor: None,
            monitor_id: 0,
            workspaces_per_monitor: 5,
            split_workspaces: true,
            week_start: WeekStart::Auto,
            notification_timeout_ms: 5_000,
        }
    }
}

pub fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"))
}

impl BarConfig {
    pub fn load() -> Self {
        Self::load_from(Self::default_path())
    }

    pub fn load_from(path: impl AsRef<std::path::Path>) -> Self {
        let path = path.as_ref();
        match std::fs::read_to_string(path) {
            Ok(raw) => json5::from_str::<BarConfig>(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn default_path() -> PathBuf {
        config_dir().join("daleph").join("bar.jsonc")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_places_system_and_tray_on_the_right() {
        let cfg = BarConfig::default();
        assert_eq!(cfg.left, vec!["workspaces"]);
        assert_eq!(cfg.center, vec!["clock"]);
        assert_eq!(cfg.right, vec!["system", "tray"]);
    }

    #[test]
    fn partial_config_keeps_default_right_modules() {
        let cfg: BarConfig = json5::from_str(r#"{ "left": ["workspaces"] }"#).unwrap();
        assert_eq!(cfg.right, vec!["system", "tray"]);
    }

    #[test]
    fn explicit_empty_right_disables_tray() {
        let cfg: BarConfig = json5::from_str(r#"{ "right": [] }"#).unwrap();
        assert!(cfg.right.is_empty());
    }

    #[test]
    fn notification_timeout_defaults_and_overrides() {
        let def = BarConfig::default();
        assert_eq!(def.notification_timeout_ms, 5_000);

        let custom: BarConfig = json5::from_str(r#"{ "notification_timeout_ms": 8000 }"#).unwrap();
        assert_eq!(custom.notification_timeout_ms, 8_000);

        let persistent: BarConfig = json5::from_str(r#"{ "notification_timeout_ms": 0 }"#).unwrap();
        assert_eq!(persistent.notification_timeout_ms, 0);
    }
}
