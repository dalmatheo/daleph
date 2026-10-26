use super::state::{IconHandle, TrayEntry};
use crate::animation::{AnimId, Animator, HoverId};
use crate::modules::{Module, ViewContext};
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use daleph_tray::{Item, Status};
use iced::alignment::{Horizontal, Vertical};
use iced::mouse::Interaction;
use iced::widget::{container, image, mouse_area, row, svg, Space};
use iced::{Border, Color, Element, Length};

#[derive(Debug, Default)]
pub struct TrayModule;

impl TrayModule {
    pub fn new() -> Self {
        Self
    }
}

impl Module for TrayModule {
    fn update(&mut self, _message: &Message) -> bool {
        false // all tray state lives in `TrayState`
    }

    fn view(&self, ctx: &ViewContext<'_>) -> Element<'_, Message> {
        let entries = ctx.tray.entries();
        if entries.is_empty() {
            return Space::new(Length::Shrink, Length::Shrink).into();
        }
        let height = ui::item_height(ctx.theme);
        let icon_gap = ui::s(ctx.theme, 2.0).max(2.0);
        let pad_x = ui::s(ctx.theme, 3.0).max(3.0);
        let style = capsule_style(ctx.theme, height);

        let mut icons = row![].spacing(icon_gap).align_y(Vertical::Center);
        for (index, entry) in entries.iter().enumerate() {
            icons = icons.push(tray_icon(
                entry,
                index as u32,
                ctx.bar_idx,
                ctx.theme,
                ctx.anim,
            ));
        }

        container(icons)
            .height(Length::Fixed(height))
            .padding([0.0, pad_x])
            .center_y(Length::Fixed(height))
            .style(move |_theme| style)
            .into()
    }
}

fn capsule_style(theme: &ThemeConfig, height: f32) -> container::Style {
    container::Style {
        background: Some(ui::iced_color(theme.muted.with_opacity(0.45)).into()),
        border: Border {
            color: ui::iced_color(theme.muted.with_opacity(0.75)),
            width: 1.0,
            radius: ui::pill_radius(height).into(),
        },
        ..container::Style::default()
    }
}

fn tray_icon<'a>(
    entry: &TrayEntry,
    index: u32,
    bar_idx: usize,
    theme: &ThemeConfig,
    anim: &Animator,
) -> Element<'a, Message> {
    let icon_px = ui::icon_size(theme);
    let slot = (ui::item_height(theme) - 2.0).max(icon_px + 4.0);
    let (tint, border) = icon_pill_appearance(entry, index, theme, anim, ui::pill_radius(slot));
    let graphic = icon_graphic(entry, icon_px, ui::iced_color(theme.foreground));
    let pill = container(graphic)
        .width(Length::Fixed(slot))
        .height(Length::Fixed(slot))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(move |_| pill_style(tint, border));
    wrap_tray_mouse_area(
        pill,
        entry.item.address.clone(),
        bar_idx,
        HoverId::TrayItem(index),
    )
}

fn pill_style(tint: iced::Color, border: iced::Border) -> container::Style {
    container::Style {
        background: Some(tint.into()),
        border,
        ..container::Style::default()
    }
}

fn wrap_tray_mouse_area<'a>(
    content: impl Into<Element<'a, Message>>,
    address: String,
    bar_idx: usize,
    id: HoverId,
) -> Element<'a, Message> {
    mouse_area(content)
        .on_press(Message::TrayActivate(address.clone()))
        .on_right_press(Message::TrayContextMenu(bar_idx, address.clone()))
        .on_middle_press(Message::TraySecondary(address))
        .on_enter(Message::BarHover(bar_idx, id, true))
        .on_exit(Message::BarHover(bar_idx, id, false))
        .interaction(Interaction::Pointer)
        .into()
}

fn icon_pill_appearance(
    entry: &TrayEntry,
    index: u32,
    theme: &ThemeConfig,
    anim: &Animator,
    radius: f32,
) -> (Color, Border) {
    let accent = Color {
        a: 1.0,
        ..ui::iced_color(theme.accent)
    };
    let hover_t = anim.hover(HoverId::TrayItem(index));
    let open_t = anim.value(AnimId::TrayOpen(index));
    let alpha = (ui::OPEN_TINT_ALPHA * open_t).max(ui::HOVER_ALPHA * hover_t);
    let border = icon_pill_border(entry.item.status, accent, open_t, radius);
    (Color { a: alpha, ..accent }, border)
}

fn icon_pill_border(status: Status, accent: Color, open_t: f32, radius: f32) -> Border {
    let border_alpha = if status == Status::NeedsAttention {
        0.75_f32.max(0.5 * open_t)
    } else {
        0.5 * open_t
    };
    if border_alpha > 0.01 {
        Border {
            color: Color {
                a: border_alpha,
                ..accent
            },
            width: 1.0,
            radius: radius.into(),
        }
    } else {
        Border {
            radius: radius.into(),
            ..Border::default()
        }
    }
}

fn icon_graphic<'a>(entry: &TrayEntry, icon_px: f32, fg: Color) -> Element<'a, Message> {
    let size = Length::Fixed(icon_px);
    match &entry.icon {
        Some(IconHandle::Raster(handle)) => image(handle.clone()).width(size).height(size).into(),
        Some(IconHandle::Vector { handle, symbolic }) => {
            let widget = svg(handle.clone()).width(size).height(size);
            if *symbolic {
                widget
                    .style(move |_theme, _status| svg::Style { color: Some(fg) })
                    .into()
            } else {
                widget.into()
            }
        }
        None => ui::smart_text(fallback_glyph(&entry.item))
            .size(12)
            .font(ui::font_semibold())
            .color(fg)
            .into(),
    }
}

fn fallback_glyph(item: &Item) -> String {
    item.title
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| (!item.id.trim().is_empty()).then_some(item.id.as_str()))
        .and_then(|s| s.trim().chars().next())
        .map(|ch| ch.to_uppercase().to_string())
        .unwrap_or_else(|| "?".into())
}
