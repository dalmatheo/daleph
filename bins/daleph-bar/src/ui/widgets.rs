use super::color::{fade, iced_color};
use super::metrics::s;
use super::smooth::SmoothScroll;
use crate::animation::mix;
use crate::Message;
use daleph_theme::ThemeConfig;
use iced::widget::{container, scrollable};
use iced::{Background, Border, Color, Element, Length};

#[derive(Clone, Copy)]
struct ScrollColors {
    thumb_idle: Color,
    thumb_area_hover: Color,
    thumb_hover: Color,
    thumb_drag: Color,
    rail_hover_bg: Color,
    radius: f32,
}

impl ScrollColors {
    fn from_theme(theme: &ThemeConfig, alpha: f32, radius: f32) -> Self {
        let alpha = alpha.clamp(0.0, 1.0);
        let muted = Color {
            a: 1.0,
            ..iced_color(theme.muted)
        };
        let fg = Color {
            a: 1.0,
            ..iced_color(theme.foreground)
        };
        let accent = Color {
            a: 1.0,
            ..iced_color(theme.accent)
        };
        Self {
            thumb_idle: fade(mix(muted, fg, 0.28), 0.55 * alpha),
            thumb_area_hover: fade(mix(muted, fg, 0.35), 0.68 * alpha),
            thumb_hover: fade(accent, 0.72 * alpha),
            thumb_drag: fade(accent, 0.95 * alpha),
            rail_hover_bg: fade(muted, 0.28 * alpha),
            radius,
        }
    }
}

fn rail_colors(c: ScrollColors, status: scrollable::Status) -> (Option<Background>, Color) {
    match status {
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered: true,
            ..
        } => (Some(c.rail_hover_bg.into()), c.thumb_hover),
        scrollable::Status::Hovered { .. } => (None, c.thumb_area_hover),
        scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged: true,
            ..
        } => (Some(c.rail_hover_bg.into()), c.thumb_drag),
        _ => (None, c.thumb_idle),
    }
}

fn build_scroll_style(colors: ScrollColors, status: scrollable::Status) -> scrollable::Style {
    let (rail_bg, scroller_color) = rail_colors(colors, status);
    let border = Border {
        radius: colors.radius.into(),
        ..Border::default()
    };
    let rail = scrollable::Rail {
        background: rail_bg,
        border,
        scroller: scrollable::Scroller {
            color: scroller_color,
            border,
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
    }
}

pub fn themed_scrollable<'a>(
    content: impl Into<Element<'a, Message>>,
    theme: &ThemeConfig,
    alpha: f32,
) -> Element<'a, Message> {
    let bar_w = s(theme, 5.0).clamp(4.0, 7.0);
    let margin = s(theme, 2.0).clamp(2.0, 4.0);
    let colors = ScrollColors::from_theme(theme, alpha, bar_w / 2.0);
    let bar = scrollable::Scrollbar::new()
        .width(bar_w)
        .margin(margin)
        .scroller_width(bar_w);

    let scroller = scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(bar))
        .style(move |_theme, status| build_scroll_style(colors, status));

    Element::new(SmoothScroll::new(scroller, s(theme, 72.0)))
}
