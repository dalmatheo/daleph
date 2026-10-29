use super::palette::Palette;
use crate::animation::mix;
use crate::{ui, Message};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, container, text};
use iced::{Border, Color, Element, Length};

pub(super) fn icon_button<'a>(
    content: Element<'a, Message>,
    message: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let sz = p.px(26.0);
    let centered = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);
    let mut btn = button(centered)
        .width(Length::Fixed(sz))
        .height(Length::Fixed(sz))
        .padding(0)
        .style(flat_hover_button(p.accent, p.fg, sz / 2.0, p.alpha));
    if let Some(msg) = message {
        btn = btn.on_press(msg);
    }
    btn.into()
}

#[derive(Clone, Copy)]
struct ActionBtnColors {
    bg: Color,
    fg: Color,
    hover: Color,
    border: Option<Color>,
    pad: [f32; 2],
    bold: bool,
    radius: f32,
}

fn action_button<'a>(
    label: &str,
    message: Option<Message>,
    c: ActionBtnColors,
    p: &Palette,
) -> Element<'a, Message> {
    let enabled = message.is_some();
    let font = if c.bold {
        ui::font_semibold()
    } else {
        ui::font_medium()
    };
    let mut btn = button(
        text(label.to_string())
            .size(p.px(12.0))
            .font(font)
            .shaping(text::Shaping::Advanced)
            .color(c.fg),
    )
    .padding(c.pad)
    .style(move |_theme, status| action_btn_style(c, enabled, status));
    if let Some(msg) = message {
        btn = btn.on_press(msg);
    }
    btn.into()
}

fn action_btn_style(c: ActionBtnColors, enabled: bool, status: button::Status) -> button::Style {
    let hovered = enabled && matches!(status, button::Status::Hovered | button::Status::Pressed);
    let border = match c.border {
        Some(color) => Border {
            color,
            width: 1.0,
            radius: c.radius.into(),
        },
        None => Border {
            radius: c.radius.into(),
            ..Border::default()
        },
    };
    button::Style {
        background: Some(if hovered { c.hover } else { c.bg }.into()),
        text_color: c.fg,
        border,
        ..button::Style::default()
    }
}

pub(super) fn primary_button<'a>(
    label: &str,
    message: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let enabled = message.is_some();
    let c = ActionBtnColors {
        bg: if enabled {
            p.accent
        } else {
            ui::fade(p.accent, 0.35)
        },
        fg: if enabled {
            p.on_accent
        } else {
            ui::fade(p.on_accent, 0.6)
        },
        hover: mix(p.accent, Color::WHITE, 0.14),
        border: None,
        pad: [p.px(7.0), p.px(14.0)],
        bold: true,
        radius: p.radius,
    };
    action_button(label, message, c, p)
}

pub(super) fn secondary_button<'a>(
    label: &str,
    message: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let c = ActionBtnColors {
        bg: p.surface,
        fg: if message.is_some() { p.fg } else { p.muted_fg },
        hover: ui::fade(p.accent, 0.18),
        border: Some(p.surface_border),
        pad: [p.px(6.0), p.px(11.0)],
        bold: false,
        radius: p.radius,
    };
    action_button(label, message, c, p)
}

pub(super) fn danger_button<'a>(
    label: &str,
    message: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let c = ActionBtnColors {
        bg: p.danger_bg,
        fg: if message.is_some() {
            p.danger
        } else {
            p.muted_fg
        },
        hover: ui::fade(p.danger, 0.26),
        border: Some(ui::fade(p.danger, 0.40)),
        pad: [p.px(6.0), p.px(11.0)],
        bold: false,
        radius: p.radius,
    };
    action_button(label, message, c, p)
}

pub(super) fn flat_hover_button(
    accent: Color,
    fg: Color,
    radius: f32,
    alpha: f32,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => Some(
                Color {
                    a: ui::HOVER_ALPHA * alpha,
                    ..accent
                }
                .into(),
            ),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: fg,
            border: Border {
                radius: radius.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    }
}
