use super::icons::{icon_close, tinted_svg};
use super::media::{notif_body_image, render_media_icon, NotifMediaHandle};
use super::messages::SystemMessage;
use super::palette::{relative_time_label, short_device_name, Palette};
use super::widgets::{icon_button, secondary_button};
use crate::{ui, Message};
use daleph_system::{NotificationItem, NotificationMedia, NotificationUrgency};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, row, text, Space};
use iced::{Border, Color, Element, Length, Padding};
use std::collections::HashMap;

type MediaCache = HashMap<NotificationMedia, Option<NotifMediaHandle>>;

pub(super) fn notification_card<'a>(
    item: &'a NotificationItem,
    media_cache: &MediaCache,
    anim_tick: u64,
    is_toast: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let (urgency_color, bg, border) = notif_card_colors(item.urgency, is_toast, p);
    let mut content = column![
        notif_header(item, media_cache, anim_tick, is_toast, urgency_color, p),
        notif_body(item, media_cache, anim_tick, is_toast, p),
    ]
    .spacing(p.px(4.0))
    .width(Length::Fill);

    if let Some(preview) = notif_body_image(item, media_cache, anim_tick, p) {
        content = content.push(preview);
    }
    if let Some(actions) = notif_actions_row(item, p) {
        content = content.push(actions);
    }

    let style = p.card_style(bg, border);
    container(content)
        .width(Length::Fill)
        .padding([p.px(8.0), p.px(10.0)])
        .style(move |_theme| style)
        .into()
}

fn notif_card_colors(
    urgency: NotificationUrgency,
    is_toast: bool,
    p: &Palette,
) -> (Color, Color, Color) {
    let urgency_color = match urgency {
        NotificationUrgency::Critical => p.danger,
        NotificationUrgency::Normal => p.accent,
        NotificationUrgency::Low => p.muted_fg,
    };
    let bg = if !is_toast && urgency == NotificationUrgency::Critical {
        p.danger_bg
    } else {
        p.surface
    };
    let border = match urgency {
        NotificationUrgency::Critical => ui::fade(p.danger, 0.55),
        NotificationUrgency::Normal if is_toast => ui::fade(p.accent, 0.45),
        _ => p.surface_border,
    };
    (urgency_color, bg, border)
}

fn notif_header<'a>(
    item: &NotificationItem,
    media_cache: &MediaCache,
    anim_tick: u64,
    is_toast: bool,
    urgency_color: Color,
    p: &Palette,
) -> Element<'a, Message> {
    let app = ui::smart_text(short_device_name(&item.app_name, 24))
        .size(p.px(11.0))
        .font(ui::font_semibold())
        .wrapping(text::Wrapping::None)
        .color(p.secondary)
        .width(Length::Fill);
    row![
        notif_header_lead(item, media_cache, anim_tick, urgency_color, p),
        app,
        text(relative_time_label(item.timestamp_secs))
            .size(p.px(10.0))
            .color(p.muted_fg),
        notif_dismiss_button(item.id, is_toast, p),
    ]
    .spacing(p.px(6.0))
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into()
}

fn notif_dismiss_button<'a>(id: u32, is_toast: bool, p: &Palette) -> Element<'a, Message> {
    let dismiss = if is_toast {
        Message::System(SystemMessage::DismissToast(id))
    } else {
        Message::System(SystemMessage::DismissNotification(id))
    };
    icon_button(
        tinted_svg(icon_close(), p.px(12.0), p.muted_fg),
        Some(dismiss),
        p,
    )
}

fn notif_header_lead<'a>(
    item: &NotificationItem,
    media_cache: &MediaCache,
    anim_tick: u64,
    urgency_color: Color,
    p: &Palette,
) -> Element<'a, Message> {
    if item.app_icon.is_some() && item.app_icon != item.icon {
        if let Some(badge) =
            render_media_icon(item.app_icon.as_ref(), media_cache, anim_tick, p.px(15.0))
        {
            return badge;
        }
    }
    let dot_sz = p.px(6.0);
    let radius = (dot_sz / 2.0).into();
    container(Space::new(Length::Fixed(dot_sz), Length::Fixed(dot_sz)))
        .width(Length::Fixed(dot_sz))
        .height(Length::Fixed(dot_sz))
        .style(move |_| container::Style {
            background: Some(urgency_color.into()),
            border: Border {
                radius,
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn notif_body<'a>(
    item: &NotificationItem,
    media_cache: &MediaCache,
    anim_tick: u64,
    is_toast: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let text_col = notif_text_column(item, is_toast, p);
    let icon_sz = p.px(36.0);
    if let Some(icon) = render_media_icon(item.icon.as_ref(), media_cache, anim_tick, icon_sz) {
        row![framed_notif_icon(icon, icon_sz, p), text_col]
            .spacing(p.px(9.0))
            .align_y(Vertical::Top)
            .width(Length::Fill)
            .into()
    } else {
        text_col
    }
}

fn notif_text_column<'a>(
    item: &NotificationItem,
    is_toast: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let mut text_col = column![].spacing(p.px(2.0)).width(Length::Fill);
    if !item.summary.is_empty() {
        text_col = text_col.push(
            ui::smart_text(short_device_name(&item.summary, 64))
                .size(p.px(12.5))
                .font(ui::font_semibold())
                .color(p.fg),
        );
    }
    if !item.body.is_empty() {
        let max_len = if is_toast { 140 } else { 220 };
        text_col = text_col.push(
            ui::smart_text(short_device_name(&item.body, max_len))
                .size(p.px(11.5))
                .color(p.secondary),
        );
    }
    text_col.into()
}

fn framed_notif_icon<'a>(
    icon: Element<'a, Message>,
    icon_sz: f32,
    p: &Palette,
) -> Element<'a, Message> {
    let (bg, border, radius) = (p.surface, p.surface_border, p.px(8.0));
    container(icon)
        .width(Length::Fixed(icon_sz + 4.0))
        .height(Length::Fixed(icon_sz + 4.0))
        .padding(2)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(move |_theme| container::Style {
            background: Some(bg.into()),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn notif_actions_row<'a>(item: &NotificationItem, p: &Palette) -> Option<Element<'a, Message>> {
    if item.actions.is_empty() {
        return None;
    }
    let mut actions = row![].spacing(p.px(6.0)).align_y(Vertical::Center);
    for action in item.actions.iter().take(3) {
        actions = actions.push(secondary_button(
            &action.label,
            Some(Message::System(SystemMessage::InvokeNotification(
                item.id,
                action.key.clone(),
            ))),
            p,
        ));
    }
    Some(
        container(actions)
            .padding(Padding {
                top: p.px(4.0),
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            })
            .into(),
    )
}
