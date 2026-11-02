use super::icons::{icon_check, icon_volume, tinted_svg};
use super::messages::SystemMessage;
use super::palette::{percent_str, short_device_name, Palette};
use super::slider::{slider_row, SliderSpec};
use crate::{ui, Message};
use daleph_system::AudioStream;
use iced::alignment::Vertical;
use iced::widget::{button, column, container, row, svg, text, Space};
use iced::{Border, Color, Element, Length};

pub(super) fn app_stream_card<'a>(stream: &'a AudioStream, p: &Palette) -> Element<'a, Message> {
    let active = !stream.muted;
    let border = if stream.running && active {
        ui::fade(p.accent, 0.36)
    } else {
        p.surface_border
    };
    let style = p.card_style(p.surface, border);
    let content = column![
        stream_header(stream, active, p),
        stream_slider(stream, active, p)
    ]
    .spacing(p.px(5.0))
    .width(Length::Fill);

    container(content)
        .width(Length::Fill)
        .padding([p.px(8.0), p.px(10.0)])
        .style(move |_theme| style)
        .into()
}

fn stream_slider<'a>(stream: &AudioStream, active: bool, p: &Palette) -> Element<'a, Message> {
    let id = stream.id;
    let pct = (stream.volume * 100.0).round() as u32;
    slider_row(
        SliderSpec {
            icon: icon_volume(stream.volume, stream.muted),
            active,
            on_icon_click: Some(Message::System(SystemMessage::StreamMuteToggle(id))),
            range: 0.0..=100.0,
            value: (stream.volume * 100.0).round().clamp(0.0, 100.0),
            on_change: move |v| Message::System(SystemMessage::StreamVolumeChanged(id, v / 100.0)),
            readout: percent_str(pct),
        },
        p,
    )
}

fn stream_header<'a>(stream: &'a AudioStream, active: bool, p: &Palette) -> Element<'a, Message> {
    let mut header = column![stream_title_row(stream, active, p)]
        .spacing(p.px(2.0))
        .width(Length::Fill);
    if let Some(media) = &stream.media_name {
        header = header.push(
            text(short_device_name(media, 38))
                .size(p.px(10.5))
                .shaping(text::Shaping::Advanced)
                .wrapping(text::Wrapping::None)
                .color(p.muted_fg),
        );
    }
    header.into()
}

fn stream_title_row<'a>(
    stream: &'a AudioStream,
    active: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let dot_color = if stream.running && active {
        p.accent
    } else {
        p.muted_fg
    };
    row![
        status_dot(dot_color, p.px(6.0)),
        text(stream.app_name.as_str())
            .size(p.px(12.0))
            .font(ui::font_semibold())
            .shaping(text::Shaping::Advanced)
            .wrapping(text::Wrapping::None)
            .color(p.fg)
            .width(Length::Fill),
    ]
    .spacing(p.px(6.0))
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into()
}

fn status_dot<'a>(color: Color, size: f32) -> Element<'a, Message> {
    container(Space::new(Length::Fixed(size), Length::Fixed(size)))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme| container::Style {
            background: Some(color.into()),
            border: Border {
                radius: (size / 2.0).into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

pub(super) fn audio_device_button<'a>(
    icon: svg::Handle,
    description: &str,
    active: bool,
    on_press: Message,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    button(device_button_row(icon, description, active, p))
        .width(Length::Fill)
        .padding([p.px(9.0), p.px(10.0)])
        .on_press(on_press)
        .style(move |_theme, status| device_button_style(&palette, active, status))
        .into()
}

fn device_button_row<'a>(
    icon: svg::Handle,
    description: &str,
    active: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let icon_color = if active { p.accent } else { p.secondary };
    let font = if active {
        ui::font_semibold()
    } else {
        ui::font_medium()
    };
    let label = text(description.to_string())
        .size(p.px(12.0))
        .font(font)
        .shaping(text::Shaping::Advanced)
        .color(p.fg)
        .width(Length::Fill);

    row![
        tinted_svg(icon, p.px(15.0), icon_color),
        label,
        device_check_mark(active, p),
    ]
    .spacing(p.px(8.0))
    .align_y(Vertical::Center)
    .into()
}

fn device_check_mark<'a>(active: bool, p: &Palette) -> Element<'a, Message> {
    if active {
        tinted_svg(icon_check(), p.px(14.0), p.accent)
    } else {
        Space::new(Length::Fixed(p.px(14.0)), Length::Fixed(p.px(14.0))).into()
    }
}

fn device_button_style(p: &Palette, active: bool, status: button::Status) -> button::Style {
    let row_bg = if active {
        ui::fade(p.accent, 0.14)
    } else {
        p.surface
    };
    let row_border = if active {
        ui::fade(p.accent, 0.45)
    } else {
        p.surface_border
    };
    let fill = match status {
        button::Status::Pressed => ui::fade(p.accent, 0.30),
        button::Status::Hovered => ui::fade(p.accent, 0.22),
        _ => row_bg,
    };
    button::Style {
        background: Some(fill.into()),
        text_color: p.fg,
        border: Border {
            color: row_border,
            width: 1.0,
            radius: p.radius.into(),
        },
        ..button::Style::default()
    }
}
