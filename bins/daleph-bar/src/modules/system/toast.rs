use super::notif_card::notification_card;
use super::palette::Palette;
use super::state::SystemState;
use crate::{ui, Message};
use daleph_system::{NotificationItem, NotificationsStatus};
use daleph_theme::ThemeConfig;
use iced::widget::{column, container};
use iced::{Element, Length};

pub fn toast_overlay_size(theme: &ThemeConfig, notif: &NotificationsStatus) -> (u32, u32) {
    let toasts = notif.visible_toasts();
    if toasts.is_empty() {
        return (1, 1);
    }
    let est_h: u32 = toasts
        .iter()
        .map(|t| estimate_toast_height(t) + 8)
        .sum::<u32>()
        + 4;
    (ui::su(theme, 356), ui::su(theme, est_h.min(580)))
}

fn estimate_toast_height(t: &NotificationItem) -> u32 {
    let mut text_h: u32 = 0;
    let chars_per_line = if t.icon.is_some() { 32 } else { 40 };
    if !t.summary.is_empty() {
        text_h += 20;
    }
    if !t.body.is_empty() {
        let lines = ((t.body.chars().count().min(140) as u32) / chars_per_line + 1).min(4);
        text_h += lines * 17 + 4;
    }
    let body_row_h = if t.icon.is_some() {
        text_h.max(42)
    } else {
        text_h
    };
    let mut card_h: u32 = 48 + body_row_h;
    if t.body_image.is_some() {
        card_h += 140;
    }
    if !t.actions.is_empty() {
        card_h += 32;
    }
    card_h
}

pub fn toast_overlay_view<'a>(theme: &ThemeConfig, sys: &'a SystemState) -> Element<'a, Message> {
    let p = Palette::from_theme(theme, 1.0);
    let toasts = sys.notifications.visible_toasts();
    let mut stack = column![].spacing(p.px(8.0)).width(Length::Fill);

    for item in toasts {
        let panel_style = ui::popup_panel_style_with_alpha(theme, 1.0);
        let card = container(notification_card(
            item,
            &sys.notif_media,
            sys.notif_anim_tick,
            true,
            &p,
        ))
        .width(Length::Fill)
        .style(move |_theme| panel_style);
        stack = stack.push(card);
    }

    container(stack)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
