use crate::animation::mix;
use daleph_theme::ThemeConfig;
use iced::widget::container;
use iced::{Border, Color};

pub const HOVER_ALPHA: f32 = 0.22;

pub const OPEN_TINT_ALPHA: f32 = 0.20;

pub fn iced_color(c: daleph_theme::Color) -> Color {
    Color {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    }
}

pub fn fade(color: Color, factor: f32) -> Color {
    Color {
        a: (color.a * factor.clamp(0.0, 1.0)).clamp(0.0, 1.0),
        ..color
    }
}

pub fn on_color(bg: daleph_theme::Color, theme: &ThemeConfig) -> Color {
    let luminance = 0.2126 * bg.r + 0.7152 * bg.g + 0.0722 * bg.b;
    if luminance > 0.45 {
        Color {
            a: 1.0,
            ..iced_color(theme.background)
        }
    } else {
        Color::WHITE
    }
}

pub fn popup_border_color(theme: &ThemeConfig) -> Color {
    let muted = Color {
        a: 1.0,
        ..iced_color(theme.muted)
    };
    let fg = Color {
        a: 1.0,
        ..iced_color(theme.foreground)
    };
    mix(muted, fg, 0.14)
}

pub fn popup_panel_style_with_alpha(theme: &ThemeConfig, alpha: f32) -> container::Style {
    let bg = fade(
        iced_color(theme.background.with_opacity(theme.opacity.background)),
        alpha,
    );
    let border_color = fade(popup_border_color(theme), alpha);
    container::Style {
        background: Some(bg.into()),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: theme.metrics.border_radius.into(),
        },
        ..container::Style::default()
    }
}

pub fn bar_border_color(theme: &ThemeConfig) -> Color {
    iced_color(theme.muted.with_opacity(0.65))
}
