use super::messages::Message;
use crate::smooth::SmoothScroll;
use daleph_theme::ThemeConfig;
use iced::widget::{container, scrollable};
use iced::{Background, Border, Color, Element, Font, Length};
use std::path::PathBuf;
use std::time::SystemTime;

pub(super) fn iced_color(c: daleph_theme::Color) -> Color {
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

pub(super) fn scale(theme: &ThemeConfig) -> f32 {
    (theme.metrics.icon_size.clamp(14.0, 48.0) / 22.0).clamp(0.85, 2.2)
}

pub(super) fn on_color(bg: daleph_theme::Color, theme: &ThemeConfig) -> Color {
    let lum = 0.2126 * bg.r + 0.7152 * bg.g + 0.0722 * bg.b;
    if lum > 0.45 {
        opaque(theme.background)
    } else {
        Color::WHITE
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

pub(super) fn current_theme_mtime(custom_path: Option<&PathBuf>) -> Option<SystemTime> {
    let path = match custom_path {
        Some(p) => p.clone(),
        None => ThemeConfig::default_path(),
    };
    std::fs::metadata(path).ok()?.modified().ok()
}

pub(super) struct ThemeState {
    pub theme: ThemeConfig,
    pub path: Option<PathBuf>,
    pub mtime: Option<SystemTime>,
    pub palette: Palette,
}

impl ThemeState {
    pub(super) fn new(theme: ThemeConfig, path: Option<PathBuf>) -> Self {
        let palette = Palette::from_theme(&theme);
        let mtime = current_theme_mtime(path.as_ref());
        Self {
            theme,
            path,
            mtime,
            palette,
        }
    }

    pub(super) fn reload_if_changed(&mut self) {
        let mtime = current_theme_mtime(self.path.as_ref());
        if mtime != self.mtime {
            self.mtime = mtime;
            self.theme = match &self.path {
                Some(path) => ThemeConfig::load_from(path),
                None => ThemeConfig::load(),
            };
            self.palette = Palette::from_theme(&self.theme);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub fg: Color,
    pub secondary: Color,
    pub muted_fg: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub panel_bg: Color,
    pub panel_border: Color,
    pub surface: Color,
    pub surface_border: Color,
    pub danger: Color,
    pub radius: f32,
    pub scale: f32,
}

impl Palette {
    pub(super) fn from_theme(theme: &ThemeConfig) -> Self {
        let sc = scale(theme);
        let bg = opaque(theme.background);
        let muted = opaque(theme.muted);
        let fg = iced_color(theme.foreground);
        Self {
            fg,
            secondary: iced_color(theme.foreground.with_opacity(0.68)),
            muted_fg: iced_color(theme.foreground.with_opacity(0.46)),
            accent: opaque(theme.accent),
            on_accent: on_color(theme.accent, theme),
            panel_bg: iced_color(theme.background.with_opacity(theme.opacity.background)),
            panel_border: mix(muted, fg, 0.16),
            surface: mix(bg, muted, 0.55),
            surface_border: fade(muted, 0.9),
            danger: Color::from_rgb(0.953, 0.545, 0.659),
            radius: (theme.metrics.border_radius - 4.0 * sc).clamp(6.0, 14.0),
            scale: sc,
        }
    }

    pub(super) fn px(&self, base: f32) -> f32 {
        (base * self.scale).round()
    }
}

#[derive(Clone, Copy)]
struct ScrollbarPalette {
    thumb_idle: Color,
    thumb_soft_hover: Color,
    thumb_hover: Color,
    thumb_drag: Color,
    rail_hover: Color,
}

impl ScrollbarPalette {
    fn from_theme(theme: &ThemeConfig) -> Self {
        let muted = opaque(theme.muted);
        let fg = opaque(theme.foreground);
        let accent = opaque(theme.accent);
        Self {
            thumb_idle: fade(mix(muted, fg, 0.28), 0.55),
            thumb_soft_hover: fade(mix(muted, fg, 0.35), 0.68),
            thumb_hover: fade(accent, 0.72),
            thumb_drag: fade(accent, 0.95),
            rail_hover: fade(muted, 0.28),
        }
    }
}

fn scrollbar_colors(
    colors: ScrollbarPalette,
    status: scrollable::Status,
) -> (Option<Background>, Color) {
    match status {
        scrollable::Status::Active => (None, colors.thumb_idle),
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered: true,
            ..
        } => (Some(colors.rail_hover.into()), colors.thumb_hover),
        scrollable::Status::Hovered { .. } => (None, colors.thumb_soft_hover),
        scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged: true,
            ..
        } => (Some(colors.rail_hover.into()), colors.thumb_drag),
        scrollable::Status::Dragged { .. } => (None, colors.thumb_idle),
    }
}

fn scrollbar_style(
    colors: ScrollbarPalette,
    radius: f32,
    status: scrollable::Status,
) -> scrollable::Style {
    let (background, color) = scrollbar_colors(colors, status);
    let border = Border {
        radius: radius.into(),
        ..Border::default()
    };
    let rail = scrollable::Rail {
        background,
        border,
        scroller: scrollable::Scroller { color, border },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
    }
}

pub(super) fn themed_smooth_scrollable<'a>(
    content: impl Into<Element<'a, Message>>,
    id: scrollable::Id,
    theme: &ThemeConfig,
) -> Element<'a, Message> {
    let sc = scale(theme);
    let colors = ScrollbarPalette::from_theme(theme);
    let bar_w = (5.0 * sc).round().clamp(4.0, 7.0);
    let margin = (2.0 * sc).round().clamp(2.0, 4.0);
    let radius = bar_w / 2.0;

    let scroller = scrollable(content)
        .id(id)
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(bar_w)
                .margin(margin)
                .scroller_width(bar_w),
        ))
        .style(move |_theme, status| scrollbar_style(colors, radius, status));

    Element::new(SmoothScroll::new(scroller, (72.0 * sc).round()))
}
