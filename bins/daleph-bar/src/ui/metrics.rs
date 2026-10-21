use daleph_theme::ThemeConfig;

pub const POPUP_GAP: i32 = 6;

const BASE_ICON_PX: f32 = 22.0;

pub fn icon_size(theme: &ThemeConfig) -> f32 {
    theme.metrics.icon_size.clamp(14.0, 48.0)
}

pub fn scale(theme: &ThemeConfig) -> f32 {
    (icon_size(theme) / BASE_ICON_PX).clamp(0.85, 2.4)
}

pub fn s(theme: &ThemeConfig, base: f32) -> f32 {
    (base * scale(theme)).round()
}

pub fn su(theme: &ThemeConfig, base: u32) -> u32 {
    (base as f32 * scale(theme)).round().max(1.0) as u32
}

pub fn popup_gap(theme: &ThemeConfig) -> i32 {
    (POPUP_GAP as f32 * scale(theme)).round() as i32
}

pub fn item_height(theme: &ThemeConfig) -> f32 {
    (icon_size(theme) * 1.32).round().clamp(20.0, 64.0)
}

pub fn pill_radius(height: f32) -> f32 {
    height / 2.0
}

pub fn inner_radius(theme: &ThemeConfig) -> f32 {
    (theme.metrics.border_radius - s(theme, 4.0)).clamp(4.0, 14.0)
}
