pub(super) use super::buttons::{
    danger_button, flat_hover_button, icon_button, primary_button, secondary_button,
};

use super::icons::tinted_svg;
use super::palette::Palette;
use crate::animation::mix;
use crate::{ui, Message};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, svg, text, Space};
use iced::{Border, Color, Element, Length};

pub(super) fn section_label<'a>(label: &str, p: &Palette) -> Element<'a, Message> {
    container(
        text(label.to_string())
            .size(p.px(11.0))
            .font(ui::font_semibold())
            .shaping(text::Shaping::Advanced)
            .color(p.muted_fg),
    )
    .padding([p.px(4.0), p.px(4.0)])
    .into()
}

pub(super) fn empty_state<'a>(
    icon: svg::Handle,
    title: &str,
    subtitle: &str,
    p: &Palette,
) -> Element<'a, Message> {
    let heading = text(title.to_string())
        .size(p.px(14.0))
        .font(ui::font_semibold())
        .shaping(text::Shaping::Advanced)
        .color(p.fg);
    let sub = text(subtitle.to_string())
        .size(p.px(12.0))
        .shaping(text::Shaping::Advanced)
        .color(p.muted_fg)
        .align_x(Horizontal::Center);
    container(
        column![tinted_svg(icon, p.px(28.0), p.muted_fg), heading, sub]
            .spacing(p.px(6.0))
            .align_x(Horizontal::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .padding(16)
    .into()
}

pub(super) fn toggle_switch<'a>(
    enabled: bool,
    interactive: bool,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let track_h = p.px(18.0);
    let track = container(switch_knob(enabled, p))
        .width(Length::Fixed(p.px(34.0)))
        .height(Length::Fixed(track_h))
        .padding([0.0, p.px(3.0)])
        .align_x(if enabled {
            Horizontal::Right
        } else {
            Horizontal::Left
        })
        .align_y(Vertical::Center);
    let palette = *p;
    let mut btn = button(track).padding(0).style(move |_theme, status| {
        toggle_track_style(&palette, enabled, interactive, track_h, status)
    });
    if interactive {
        btn = btn.on_press(message);
    }
    btn.into()
}

fn toggle_track_style(
    p: &Palette,
    enabled: bool,
    interactive: bool,
    track_h: f32,
    status: button::Status,
) -> button::Style {
    let (track_bg, track_border, track_hover) = if enabled {
        (p.accent, p.accent, mix(p.accent, Color::WHITE, 0.12))
    } else {
        (p.surface, p.surface_border, ui::fade(p.accent, 0.16))
    };
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let fill = if interactive && hovered {
        track_hover
    } else {
        track_bg
    };
    let radius = (track_h / 2.0).into();
    button::Style {
        background: Some(fill.into()),
        border: Border {
            color: track_border,
            width: 1.0,
            radius,
        },
        ..button::Style::default()
    }
}

fn switch_knob<'a>(enabled: bool, p: &Palette) -> Element<'a, Message> {
    let color = if enabled { p.on_accent } else { p.secondary };
    let sz = p.px(12.0);
    container(Space::new(Length::Fixed(sz), Length::Fixed(sz)))
        .width(Length::Fixed(sz))
        .height(Length::Fixed(sz))
        .style(move |_theme| container::Style {
            background: Some(color.into()),
            border: Border {
                radius: (sz / 2.0).into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}
