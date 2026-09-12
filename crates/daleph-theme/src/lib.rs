mod color;
mod style;

pub use color::Color;
pub use style::{Metrics, Opacity, Style};

use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
struct RawTheme {
    colors: RawColors,
    opacity: Opacity,
    metrics: Metrics,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct RawColors {
    background: String,
    foreground: String,
    accent: String,
    muted: String,
}

impl Default for RawColors {
    fn default() -> Self {
        Self {
            background: "#11111bff".into(),
            foreground: "#cdd6f4".into(),
            accent: "#89b4fa".into(),
            muted: "#313244".into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeConfig {
    pub background: Color,
    pub foreground: Color,
    pub accent: Color,
    pub muted: Color,
    pub opacity: Opacity,
    pub metrics: Metrics,
}

impl ThemeConfig {
    pub fn fallback() -> Self {
        Self::from_raw(RawTheme::default())
    }

    pub fn load_from(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref();
        match std::fs::read_to_string(path) {
            Ok(raw) => match serde_json::from_str::<RawTheme>(&raw) {
                Ok(parsed) => Self::from_raw(parsed),
                Err(err) => {
                    eprintln!(
                        "daleph-theme: {} is not valid JSON ({err}): using built-in defaults",
                        path.display()
                    );
                    Self::fallback()
                }
            },
            Err(_) => Self::fallback(),
        }
    }

    pub fn load() -> Self {
        Self::load_from(Self::default_path())
    }

    pub fn default_path() -> PathBuf {
        config_dir().join("daleph").join("theme.json")
    }

    fn from_raw(raw: RawTheme) -> Self {
        let parse = |hex: &str, fallback: Color| Color::from_hex(hex).unwrap_or(fallback);
        Self {
            background: parse(
                &raw.colors.background,
                Color::from_u8(0x11, 0x11, 0x1b, 0xff),
            ),
            foreground: parse(
                &raw.colors.foreground,
                Color::from_u8(0xcd, 0xd6, 0xf4, 0xff),
            ),
            accent: parse(&raw.colors.accent, Color::from_u8(0x89, 0xb4, 0xfa, 0xff)),
            muted: parse(&raw.colors.muted, Color::from_u8(0x31, 0x32, 0x44, 0xff)),
            opacity: raw.opacity,
            metrics: raw.metrics.resolved(),
        }
    }

    pub fn bar_background(&self) -> Style {
        Style {
            background: self.background.with_opacity(self.opacity.background),
            border_color: Color::TRANSPARENT,
            border_width: 0.0,
            border_radius: 0.0,
            text_color: self.foreground.with_opacity(self.opacity.foreground),
        }
    }

    pub fn button_pill(&self, active: bool) -> Style {
        let background = if active { self.accent } else { self.muted };
        Style {
            background: background.with_opacity(self.opacity.background),
            border_color: Color::TRANSPARENT,
            border_width: 0.0,
            border_radius: self.metrics.border_radius,
            text_color: if active {
                Color::BLACK
            } else {
                self.foreground.with_opacity(self.opacity.foreground)
            },
        }
    }
}

fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_falls_back_silently() {
        let theme = ThemeConfig::load_from("/nonexistent/path/theme.json");
        assert_eq!(theme.background, Color::from_hex("#11111bff").unwrap());
    }

    #[test]
    fn malformed_json_falls_back() {
        let dir = std::env::temp_dir().join(format!("daleph-theme-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("theme.json");
        std::fs::write(&path, "{ not json at all").unwrap();

        let theme = ThemeConfig::load_from(&path);
        assert_eq!(theme.accent, Color::from_hex("#89b4fa").unwrap());

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn partial_override_keeps_other_defaults() {
        let dir = std::env::temp_dir().join(format!("daleph-theme-test2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("theme.json");
        std::fs::write(&path, r##"{ "colors": { "accent": "#ff00ff" } }"##).unwrap();

        let theme = ThemeConfig::load_from(&path);
        assert_eq!(theme.accent, Color::from_hex("#ff00ff").unwrap());
        assert_eq!(theme.foreground, Color::from_hex("#cdd6f4").unwrap());

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn button_pill_swaps_fill_when_active() {
        let theme = ThemeConfig::fallback();
        let active = theme.button_pill(true);
        let inactive = theme.button_pill(false);
        assert_ne!(
            active.background.to_rgba_f32(),
            inactive.background.to_rgba_f32()
        );
    }
}
