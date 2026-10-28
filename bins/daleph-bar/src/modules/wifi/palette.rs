use crate::animation::mix;
use crate::ui;
use daleph_theme::ThemeConfig;
use iced::widget::container;
use iced::{Border, Color};

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub(super) fg: Color,
    pub(super) secondary: Color,
    pub(super) muted_fg: Color,
    pub(super) accent: Color,
    pub(super) on_accent: Color,
    pub(super) surface: Color,
    pub(super) surface_border: Color,
    pub(super) danger: Color,
    pub(super) danger_bg: Color,
    pub(super) input_bg: Color,
    pub(super) radius: f32,
    pub(super) alpha: f32,
    pub(super) scale: f32,
}

impl Palette {
    pub(super) fn from_theme(theme: &ThemeConfig, reveal: f32) -> Self {
        let alpha = reveal.clamp(0.0, 1.0);
        let (surface, surface_border, input_bg) = derived_surfaces(theme, alpha);
        let danger = ui::fade(Color::from_rgb(0.953, 0.545, 0.659), alpha);
        Self {
            fg: ui::fade(ui::iced_color(theme.foreground), alpha),
            secondary: ui::fade(ui::iced_color(theme.foreground.with_opacity(0.68)), alpha),
            muted_fg: ui::fade(ui::iced_color(theme.foreground.with_opacity(0.45)), alpha),
            accent: ui::fade(
                Color {
                    a: 1.0,
                    ..ui::iced_color(theme.accent)
                },
                alpha,
            ),
            on_accent: ui::fade(ui::on_color(theme.accent, theme), alpha),
            surface,
            surface_border,
            danger,
            danger_bg: ui::fade(danger, 0.16),
            input_bg,
            radius: ui::inner_radius(theme),
            alpha,
            scale: ui::scale(theme),
        }
    }

    pub(super) fn px(&self, base: f32) -> f32 {
        (base * self.scale).round()
    }

    pub(super) fn card_style(&self, bg: Color, border: Color) -> container::Style {
        container::Style {
            background: Some(bg.into()),
            border: Border {
                color: border,
                width: 1.0,
                radius: self.radius.into(),
            },
            ..container::Style::default()
        }
    }
}

fn derived_surfaces(theme: &ThemeConfig, alpha: f32) -> (Color, Color, Color) {
    let muted = Color {
        a: 1.0,
        ..ui::iced_color(theme.muted)
    };
    let bg = Color {
        a: 1.0,
        ..ui::iced_color(theme.background)
    };
    (
        ui::fade(mix(bg, muted, 0.55), alpha),
        ui::fade(muted, 0.9 * alpha),
        ui::fade(mix(bg, muted, 0.35), alpha),
    )
}
