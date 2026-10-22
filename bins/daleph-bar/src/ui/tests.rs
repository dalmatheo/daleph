use super::*;
use daleph_theme::ThemeConfig;
use iced::Color;

#[test]
fn item_height_scales_from_logical_icon_size() {
    let mut theme = ThemeConfig::fallback();
    assert_eq!(icon_size(&theme), 23.0);
    assert_eq!(item_height(&theme), 30.0);
    assert_eq!(theme.metrics.bar_height, 38.0);

    theme.metrics = daleph_theme::Metrics::from_icon_size(26.0);
    assert_eq!(icon_size(&theme), 26.0);
    assert_eq!(item_height(&theme), 34.0);
    assert_eq!(theme.metrics.bar_height, 42.0);
}

#[test]
fn on_color_picks_dark_on_light_accent_and_white_on_dark_accent() {
    let theme = ThemeConfig::fallback();
    let on_light = on_color(theme.accent, &theme);
    assert!(on_light.r < 0.2 && on_light.g < 0.2 && on_light.b < 0.2);

    let dark_accent = daleph_theme::Color::from_hex("#1d4ed8").unwrap();
    assert_eq!(on_color(dark_accent, &theme), Color::WHITE);
}
