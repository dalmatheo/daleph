pub(super) use super::buttons::{
    danger_button, flat_hover_button, icon_button, primary_button, secondary_button,
};

use super::icons::tinted_svg;
use super::palette::Palette;
use crate::animation::mix;
use crate::{ui, Message};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, svg, text, text_input, Space};
use iced::{Border, Color, Element, Length};

pub(super) fn empty_state<'a>(
    icon: svg::Handle,
    title: &str,
    subtitle: &str,
    p: &Palette,
) -> Element<'a, Message> {
    let heading = text(title.to_string())
        .size(14)
        .font(ui::font_semibold())
        .shaping(text::Shaping::Advanced)
        .color(p.fg);
    let sub = text(subtitle.to_string())
        .size(12)
        .shaping(text::Shaping::Advanced)
        .color(p.muted_fg)
        .align_x(Horizontal::Center);
    container(
        column![tinted_svg(icon, 28.0, p.muted_fg), heading, sub]
            .spacing(6)
            .align_x(Horizontal::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .padding(16)
    .into()
}

pub(super) fn field_block<'a>(
    label: &str,
    control: Element<'a, Message>,
    p: &Palette,
) -> Element<'a, Message> {
    column![
        text(label.to_string())
            .size(p.px(11.0))
            .font(ui::font_semibold())
            .shaping(text::Shaping::Advanced)
            .color(p.secondary),
        control,
    ]
    .spacing(p.px(5.0))
    .width(Length::Fill)
    .into()
}

pub(super) fn styled_input<'a>(
    placeholder: &str,
    value: &str,
    secure: bool,
    p: &Palette,
) -> iced::widget::TextInput<'a, Message> {
    let palette = *p;
    text_input(placeholder, value)
        .secure(secure)
        .size(p.px(13.0))
        .padding([p.px(7.0), p.px(10.0)])
        .width(Length::Fill)
        .style(move |_theme, status| input_style(&palette, status))
}

fn input_style(p: &Palette, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused => p.accent,
        text_input::Status::Hovered => ui::fade(p.accent, 0.45),
        _ => p.surface_border,
    };
    text_input::Style {
        background: p.input_bg.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: p.radius.into(),
        },
        icon: p.muted_fg,
        placeholder: p.muted_fg,
        value: p.fg,
        selection: ui::fade(p.accent, 0.35),
    }
}

pub(super) fn choice_pill<'a>(
    label: &str,
    selected: bool,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let fg = if selected { p.on_accent } else { p.secondary };
    let font = if selected {
        ui::font_semibold()
    } else {
        ui::font_medium()
    };
    let palette = *p;

    button(
        text(label.to_string())
            .size(p.px(11.0))
            .font(font)
            .shaping(text::Shaping::Advanced)
            .color(fg),
    )
    .padding([p.px(5.0), p.px(8.0)])
    .on_press(message)
    .style(move |_theme, status| choice_pill_style(&palette, selected, status))
    .into()
}

fn choice_pill_style(p: &Palette, selected: bool, status: button::Status) -> button::Style {
    let bg = if selected { p.accent } else { p.surface };
    let fg = if selected { p.on_accent } else { p.secondary };
    let border = if selected { p.accent } else { p.surface_border };
    let hover = if selected {
        mix(p.accent, Color::WHITE, 0.12)
    } else {
        ui::fade(p.accent, 0.18)
    };
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: Some(if hovered { hover } else { bg }.into()),
        text_color: fg,
        border: Border {
            color: border,
            width: 1.0,
            radius: p.radius.into(),
        },
        ..button::Style::default()
    }
}

pub(super) fn toggle_row<'a>(
    label: &str,
    checked: bool,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    row![
        text(label.to_string())
            .size(p.px(12.0))
            .font(ui::font_medium())
            .shaping(text::Shaping::Advanced)
            .color(p.fg)
            .width(Length::Fill),
        radio_switch(checked, true, message, p),
    ]
    .align_y(Vertical::Center)
    .into()
}

pub(super) fn radio_switch<'a>(
    enabled: bool,
    interactive: bool,
    message: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let mut btn = button(switch_track(enabled, p))
        .padding(0)
        .style(|_theme, _status| button::Style {
            background: None,
            ..button::Style::default()
        });
    if interactive {
        btn = btn.on_press(message);
    }
    btn.into()
}

fn switch_track<'a>(enabled: bool, p: &Palette) -> Element<'a, Message> {
    let track_bg = if enabled { p.accent } else { p.surface };
    let track_border = if enabled { p.accent } else { p.surface_border };
    let track_h = p.px(18.0);
    container(switch_knob(enabled, p))
        .width(Length::Fixed(p.px(34.0)))
        .height(Length::Fixed(track_h))
        .padding([0.0, p.px(3.0)])
        .align_x(if enabled {
            Horizontal::Right
        } else {
            Horizontal::Left
        })
        .align_y(Vertical::Center)
        .style(move |_theme| container::Style {
            background: Some(track_bg.into()),
            border: Border {
                color: track_border,
                width: 1.0,
                radius: (track_h / 2.0).into(),
            },
            ..container::Style::default()
        })
        .into()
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

pub(super) fn badge<'a>(label: &str, fg: Color, bg: Color, p: &Palette) -> Element<'a, Message> {
    let radius = p.px(6.0);
    container(
        text(label.to_string())
            .size(p.px(10.0))
            .font(ui::font_semibold())
            .shaping(text::Shaping::Advanced)
            .color(fg),
    )
    .padding([2.0, p.px(6.0)])
    .style(move |_theme| container::Style {
        background: Some(bg.into()),
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}
