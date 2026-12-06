use daleph_theme::ThemeConfig;
use iced::widget::{button, container, text_input};
use iced::{Border, Color, Font};

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub fg: Color,
    pub secondary: Color,
    pub muted_fg: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub backdrop: Color,
    pub card_bg: Color,
    pub card_border: Color,
    pub surface: Color,
    pub surface_border: Color,
    pub danger: Color,
    pub radius: f32,
    pub outer_radius: f32,
    pub scale: f32,
}

impl Default for Palette {
    fn default() -> Self {
        Self::from_theme(&ThemeConfig::fallback())
    }
}

impl Palette {
    pub(super) fn from_theme(theme: &ThemeConfig) -> Self {
        let sc = (theme.metrics.icon_size.clamp(14.0, 48.0) / 22.0).clamp(0.85, 2.2);
        let bg = opaque(theme.background);
        let muted = opaque(theme.muted);
        let fg = iced_color(theme.foreground);
        Self {
            fg,
            secondary: iced_color(theme.foreground.with_opacity(0.74)),
            muted_fg: iced_color(theme.foreground.with_opacity(0.50)),
            accent: opaque(theme.accent),
            on_accent: on_color(theme.accent, theme),
            backdrop: bg,
            card_bg: iced_color(
                theme
                    .background
                    .with_opacity(theme.opacity.background.clamp(0.72, 0.96)),
            ),
            card_border: mix(muted, fg, 0.18),
            surface: mix(bg, muted, 0.58),
            surface_border: fade(muted, 0.92),
            danger: Color::from_rgb(0.953, 0.545, 0.659),
            radius: (theme.metrics.border_radius - 3.0 * sc).clamp(6.0, 14.0),
            outer_radius: theme.metrics.border_radius.clamp(10.0, 22.0),
            scale: sc,
        }
    }

    pub(super) fn px(self, base: f32) -> f32 {
        (base * self.scale).round()
    }
}

pub(super) fn font_medium() -> Font {
    Font {
        weight: iced::font::Weight::Medium,
        ..Font::DEFAULT
    }
}

pub(super) fn font_semibold() -> Font {
    Font {
        weight: iced::font::Weight::Semibold,
        ..Font::DEFAULT
    }
}

pub(super) fn fade(c: Color, factor: f32) -> Color {
    Color {
        a: (c.a * factor.clamp(0.0, 1.0)).clamp(0.0, 1.0),
        ..c
    }
}

pub(super) fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn iced_color(c: daleph_theme::Color) -> Color {
    Color {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    }
}

fn opaque(c: daleph_theme::Color) -> Color {
    Color {
        a: 1.0,
        ..iced_color(c)
    }
}

fn on_color(bg: daleph_theme::Color, theme: &ThemeConfig) -> Color {
    let lum = 0.2126 * bg.r + 0.7152 * bg.g + 0.0722 * bg.b;
    if lum > 0.45 {
        opaque(theme.background)
    } else {
        Color::WHITE
    }
}

pub(super) fn card_style(p: Palette) -> container::Style {
    container::Style {
        background: Some(p.card_bg.into()),
        border: Border {
            color: p.card_border,
            width: 1.2,
            radius: p.outer_radius.into(),
        },
        ..container::Style::default()
    }
}

pub(super) fn avatar_style(p: Palette) -> container::Style {
    container::Style {
        background: Some(fade(p.accent, 0.16).into()),
        border: Border {
            color: fade(p.accent, 0.45),
            width: 1.2,
            radius: p.px(28.0).into(),
        },
        ..container::Style::default()
    }
}

pub(super) fn input_box_style(p: Palette, focused: bool, error: bool) -> container::Style {
    let border = if error {
        p.danger
    } else if focused {
        p.accent
    } else {
        p.surface_border
    };
    container::Style {
        background: Some(p.surface.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: p.radius.into(),
        },
        ..container::Style::default()
    }
}

pub(super) fn transparent_input_style(p: Palette) -> text_input::Style {
    text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: Border::default(),
        icon: p.muted_fg,
        placeholder: p.muted_fg,
        value: p.fg,
        selection: fade(p.accent, 0.35),
    }
}

pub(super) fn pill_style(p: Palette, active: bool, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let bg = if active {
        mix(p.surface, p.accent, if hovered { 0.32 } else { 0.22 })
    } else if hovered {
        mix(p.surface, p.accent, 0.16)
    } else {
        fade(p.card_bg, 0.86)
    };
    button::Style {
        background: Some(bg.into()),
        text_color: if active { p.fg } else { p.secondary },
        border: Border {
            color: if active {
                fade(p.accent, 0.55)
            } else {
                p.card_border
            },
            width: 1.0,
            radius: p.px(99.0).into(),
        },
        ..button::Style::default()
    }
}

pub(super) fn primary_button_style(
    p: Palette,
    disabled: bool,
    status: button::Status,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let bg = if disabled {
        fade(p.accent, 0.45)
    } else if hovered {
        mix(p.accent, Color::WHITE, 0.14)
    } else {
        p.accent
    };
    button::Style {
        background: Some(bg.into()),
        text_color: p.on_accent,
        border: Border {
            radius: p.radius.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

pub(super) fn banner_style(p: Palette, is_error: bool) -> container::Style {
    let tone = if is_error { p.danger } else { p.accent };
    container::Style {
        background: Some(fade(tone, 0.16).into()),
        border: Border {
            color: fade(tone, 0.45),
            width: 1.0,
            radius: p.radius.into(),
        },
        ..container::Style::default()
    }
}

pub(super) fn danger_button_style(p: Palette, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: Some(fade(p.danger, if hovered { 0.34 } else { 0.20 }).into()),
        text_color: p.danger,
        border: Border {
            color: fade(p.danger, 0.55),
            width: 1.0,
            radius: p.px(99.0).into(),
        },
        ..button::Style::default()
    }
}
