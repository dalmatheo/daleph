use crate::color::Color;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default)]
pub struct Opacity {
    pub background: f32,
    pub foreground: f32,
}

impl Default for Opacity {
    fn default() -> Self {
        Self {
            background: 0.96,
            foreground: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default)]
pub struct Metrics {
    pub icon_size: f32,
    pub border_radius: f32,
    pub padding: f32,
    pub spacing: f32,
    pub bar_height: f32,
}

impl Default for Metrics {
    fn default() -> Self {
        Self::from_icon_size(23.0)
    }
}

impl Metrics {
    #[must_use]
    pub fn from_icon_size(icon_size: f32) -> Self {
        let icon_px = icon_size.round().clamp(14.0, 48.0);
        let item_h = (icon_px * 1.32).round();
        let bar_pad_v = (icon_px * 0.17).round().max(3.0);
        Self {
            icon_size: icon_px,
            border_radius: (icon_px * 0.55).round().max(8.0),
            padding: (icon_px * 0.38).round().max(6.0),
            spacing: (icon_px * 0.28).round().max(4.0),
            bar_height: item_h + 2.0 * bar_pad_v,
        }
    }

    #[must_use]
    pub fn resolved(self) -> Self {
        Self::from_icon_size(self.icon_size)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub background: Color,
    pub border_color: Color,
    pub border_width: f32,
    pub border_radius: f32,
    pub text_color: Color,
}
