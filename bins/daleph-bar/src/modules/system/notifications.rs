use super::icons::icon_bell;
use super::messages::SystemMessage;
use super::notif_card::notification_card;
use super::palette::Palette;
use super::state::SystemState;
use super::widgets::{danger_button, empty_state};
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use iced::alignment::Vertical;
use iced::widget::{column, container, row, text};
use iced::{Element, Length, Padding};

pub(super) fn notifications_view<'a>(
    theme: &ThemeConfig,
    sys: &'a SystemState,
    p: &Palette,
) -> Element<'a, Message> {
    if !sys.notifications.available {
        return empty_state(
            icon_bell(true),
            "Another notification daemon is active",
            "Stop mako or dunst to use Daleph's built-in notifications.",
            p,
        );
    }
    if sys.notifications.items.is_empty() {
        return empty_notifications_state(sys.notifications.dnd, p);
    }
    let padded = container(notifications_list(sys, p))
        .width(Length::Fill)
        .padding(Padding {
            top: 0.0,
            right: p.px(8.0),
            bottom: 0.0,
            left: 0.0,
        });
    ui::themed_scrollable(padded, theme, p.alpha)
}

fn notifications_list<'a>(sys: &'a SystemState, p: &Palette) -> Element<'a, Message> {
    let mut list = column![notifications_summary_bar(sys, p)]
        .spacing(p.px(8.0))
        .width(Length::Fill);
    for item in &sys.notifications.items {
        list = list.push(notification_card(
            item,
            &sys.notif_media,
            sys.notif_anim_tick,
            false,
            p,
        ));
    }
    list.into()
}

fn empty_notifications_state<'a>(dnd: bool, p: &Palette) -> Element<'a, Message> {
    let title = if dnd {
        "Do Not Disturb is on"
    } else {
        "All caught up"
    };
    let sub = if dnd {
        "Incoming notifications will be saved silently here."
    } else {
        "New desktop notifications will appear here."
    };
    empty_state(icon_bell(dnd), title, sub, p)
}

fn notifications_summary_bar<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let count = sys.notifications.items.len();
    let plural = if count == 1 { "" } else { "s" };
    let (msg, color) = if sys.notifications.dnd {
        ("Popups silenced (DND)".to_string(), p.accent)
    } else {
        (format!("{count} notification{plural}"), p.muted_fg)
    };
    let label = text(msg)
        .size(p.px(11.0))
        .font(ui::font_medium())
        .color(color)
        .width(Length::Fill);

    row![
        label,
        danger_button(
            "Clear all",
            Some(Message::System(SystemMessage::DismissAllNotifications)),
            p,
        ),
    ]
    .spacing(p.px(6.0))
    .align_y(Vertical::Center)
    .width(Length::Fill)
    .into()
}
