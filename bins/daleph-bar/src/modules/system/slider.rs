use super::icons::tinted_svg;
use super::palette::Palette;
use super::widgets::icon_button;
use crate::{ui, Message};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{container, row, slider, svg, text};
use iced::{Border, Element, Length};
use std::ops::RangeInclusive;

pub(super) struct SliderSpec<'a, F> {
    pub(super) icon: svg::Handle,
    pub(super) active: bool,
    pub(super) on_icon_click: Option<Message>,
    pub(super) range: RangeInclusive<f32>,
    pub(super) value: f32,
    pub(super) on_change: F,
    pub(super) readout: &'a str,
}

pub(super) fn slider_row<'a>(
    spec: SliderSpec<'a, impl Fn(f32) -> Message + 'a>,
    p: &Palette,
) -> Element<'a, Message> {
    let icon_widget = slider_icon_widget(spec.icon, spec.active, spec.on_icon_click, p);
    let bar = styled_slider(spec.range, spec.value, spec.on_change, spec.active, p);
    let readout_badge = slider_readout(spec.readout, spec.active, p);

    row![icon_widget, bar, readout_badge]
        .width(Length::Fill)
        .spacing(p.px(8.0))
        .align_y(Vertical::Center)
        .into()
}

fn slider_icon_widget<'a>(
    icon: svg::Handle,
    active: bool,
    on_icon_click: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let color = if active { p.accent } else { p.muted_fg };
    if let Some(msg) = on_icon_click {
        return icon_button(tinted_svg(icon, p.px(15.0), color), Some(msg), p);
    }
    container(tinted_svg(icon, p.px(15.0), color))
        .width(Length::Fixed(p.px(26.0)))
        .height(Length::Fixed(p.px(26.0)))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

fn styled_slider<'a>(
    range: RangeInclusive<f32>,
    value: f32,
    on_change: impl Fn(f32) -> Message + 'a,
    active: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let palette = *p;
    slider(range, value, on_change)
        .step(1.0_f32)
        .width(Length::Fill)
        .style(move |_theme, status| slider_style(&palette, active, status))
        .into()
}

fn slider_style(p: &Palette, active: bool, status: slider::Status) -> slider::Style {
    let fill = if active { p.accent } else { p.muted_fg };
    let track_bg = ui::fade(p.fg, 0.14);
    let rail_h = p.px(5.0).max(4.0);
    let handle_r = p.px(7.0).max(6.0);
    let hovered = matches!(status, slider::Status::Hovered | slider::Status::Dragged);
    slider::Style {
        rail: slider::Rail {
            backgrounds: (fill.into(), track_bg.into()),
            width: rail_h,
            border: Border {
                radius: (rail_h / 2.0).into(),
                ..Border::default()
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle {
                radius: if hovered { handle_r + 1.0 } else { handle_r },
            },
            background: p.fg.into(),
            border_width: 1.5,
            border_color: fill,
        },
    }
}

fn slider_readout<'a>(readout: &'a str, active: bool, p: &Palette) -> Element<'a, Message> {
    let color = if active { p.fg } else { p.muted_fg };
    container(
        text(readout)
            .size(p.px(12.0))
            .font(ui::font_semibold())
            .wrapping(text::Wrapping::None)
            .color(color),
    )
    .width(Length::Fixed(p.px(42.0)))
    .align_x(Horizontal::Right)
    .align_y(Vertical::Center)
    .into()
}
