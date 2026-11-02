use super::icons::{icon_chevron_right, tinted_svg};
use super::palette::Palette;
use crate::animation::mix;
use crate::{ui, Message};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, svg, text};
use iced::{Border, Color, Element, Length};

pub(super) struct TileSpec<'a> {
    pub(super) icon: svg::Handle,
    pub(super) title: &'a str,
    pub(super) subtitle: &'a str,
    pub(super) active: bool,
    pub(super) on_toggle: Option<Message>,
    pub(super) on_open: Option<Message>,
}

pub(super) fn quick_tile<'a>(spec: TileSpec<'_>, p: &Palette) -> Element<'a, Message> {
    let icon_btn = tile_icon_button(spec.icon, spec.active, spec.on_toggle.clone(), p);
    let mut content = row![
        icon_btn,
        tile_labels(spec.title, spec.subtitle, spec.active, p)
    ]
    .spacing(p.px(9.0))
    .width(Length::Fill)
    .height(Length::Fill)
    .align_y(Vertical::Center);
    if spec.on_open.is_some() {
        content = content.push(tinted_svg(icon_chevron_right(), p.px(14.0), p.secondary));
    }

    let (palette, active) = (*p, spec.active);
    let mut tile_btn = button(content)
        .width(Length::Fill)
        .height(Length::Fixed(p.px(56.0)))
        .padding([0.0, p.px(10.0)])
        .style(move |_theme, status| tile_button_style(&palette, active, status));
    if let Some(msg) = spec.on_open.or(spec.on_toggle) {
        tile_btn = tile_btn.on_press(msg);
    }
    tile_btn.into()
}

fn tile_labels<'a>(title: &str, subtitle: &str, active: bool, p: &Palette) -> Element<'a, Message> {
    column![
        text(title.to_string())
            .size(p.px(12.0))
            .font(ui::font_semibold())
            .wrapping(text::Wrapping::None)
            .color(p.fg),
        text(subtitle.to_string())
            .size(p.px(11.0))
            .shaping(text::Shaping::Advanced)
            .wrapping(text::Wrapping::None)
            .color(if active { p.accent } else { p.muted_fg }),
    ]
    .spacing(2)
    .width(Length::Fill)
    .into()
}

fn tile_icon_button<'a>(
    icon: svg::Handle,
    active: bool,
    on_toggle: Option<Message>,
    p: &Palette,
) -> Element<'a, Message> {
    let circle_sz = p.px(34.0);
    let icon_fg = if active { p.on_accent } else { p.secondary };
    let palette = *p;
    let mut btn = button(
        container(tinted_svg(icon, p.px(16.0), icon_fg))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(circle_sz))
    .height(Length::Fixed(circle_sz))
    .padding(0)
    .style(move |_theme, status| tile_circle_style(&palette, active, circle_sz, status));
    if let Some(msg) = on_toggle {
        btn = btn.on_press(msg);
    }
    btn.into()
}

fn tile_circle_style(
    p: &Palette,
    active: bool,
    circle_sz: f32,
    status: button::Status,
) -> button::Style {
    let fill = match (active, status) {
        (true, button::Status::Pressed) => mix(p.accent, Color::BLACK, 0.12),
        (true, button::Status::Hovered) => mix(p.accent, Color::WHITE, 0.16),
        (true, _) => p.accent,
        (false, button::Status::Pressed) => ui::fade(p.fg, 0.28),
        (false, button::Status::Hovered) => ui::fade(p.fg, 0.20),
        (false, _) => ui::fade(p.fg, 0.10),
    };
    button::Style {
        background: Some(fill.into()),
        border: Border {
            radius: (circle_sz / 2.0).into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

fn tile_button_style(p: &Palette, active: bool, status: button::Status) -> button::Style {
    let fill = match status {
        button::Status::Pressed => ui::fade(p.accent, 0.30),
        button::Status::Hovered if active => ui::fade(p.accent, 0.24),
        button::Status::Hovered => ui::fade(p.accent, 0.12),
        _ if active => ui::fade(p.accent, 0.16),
        _ => p.surface,
    };
    let border = if active {
        ui::fade(p.accent, 0.45)
    } else {
        p.surface_border
    };
    button::Style {
        background: Some(fill.into()),
        text_color: p.fg,
        border: Border {
            color: border,
            width: 1.0,
            radius: p.radius.into(),
        },
        ..button::Style::default()
    }
}
