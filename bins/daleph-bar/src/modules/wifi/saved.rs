use super::icons::{icon_trash, icon_wifi_empty, tinted_svg};
use super::messages::WifiMessage;
use super::palette::Palette;
use super::state::WifiState;
use super::widgets::{badge, choice_pill, empty_state, icon_button, secondary_button};
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use daleph_wifi::SavedNetwork;
use iced::alignment::Vertical;
use iced::widget::{column, container, row, text};
use iced::{Element, Length};

pub(super) fn saved_view<'a>(
    theme: &ThemeConfig,
    state: &'a WifiState,
    p: &Palette,
) -> Element<'a, Message> {
    if state.saved.is_empty() {
        return empty_state(
            icon_wifi_empty(),
            "No saved networks",
            "Networks you connect to will appear here.",
            p,
        );
    }

    let busy = state.busy.is_some();
    let enabled = state.status.enabled;
    let mut list = column![].spacing(6);
    for profile in &state.saved {
        list = list.push(saved_profile_card(profile, busy, enabled, p));
    }
    ui::themed_scrollable(list, theme, p.alpha)
}

fn saved_profile_card<'a>(
    profile: &SavedNetwork,
    busy: bool,
    wifi_enabled: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let style = p.card_style(p.surface, p.surface_border);
    container(
        row![
            container(saved_profile_title(profile, p)).width(Length::Fill),
            saved_profile_actions(profile, busy, wifi_enabled, p),
        ]
        .spacing(6)
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .padding([8, 10])
    .style(move |_theme| style)
    .into()
}

fn saved_profile_title<'a>(profile: &SavedNetwork, p: &Palette) -> Element<'a, Message> {
    let mut title = row![text(profile.ssid.clone())
        .size(13)
        .font(ui::font_medium())
        .shaping(text::Shaping::Advanced)
        .wrapping(text::Wrapping::None)
        .color(p.fg),]
    .spacing(6)
    .align_y(Vertical::Center);

    if profile.active {
        title = title.push(badge("Active", p.accent, ui::fade(p.accent, 0.18), p));
    }
    title.into()
}

fn saved_profile_actions<'a>(
    profile: &SavedNetwork,
    busy: bool,
    wifi_enabled: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let mut right = row![autoconnect_pill(profile, p)]
        .spacing(4)
        .align_y(Vertical::Center);
    if !profile.active && wifi_enabled {
        right = right.push(secondary_button(
            "Join",
            (!busy).then(|| Message::Wifi(WifiMessage::ConnectSaved(profile.uuid.clone()))),
            p,
        ));
    }
    right
        .push(icon_button(
            tinted_svg(icon_trash(), 13.0, p.danger),
            (!busy).then(|| Message::Wifi(WifiMessage::Forget(profile.uuid.clone()))),
            p,
        ))
        .into()
}

fn autoconnect_pill<'a>(profile: &SavedNetwork, p: &Palette) -> Element<'a, Message> {
    choice_pill(
        if profile.autoconnect {
            "Auto ✓"
        } else {
            "Manual"
        },
        profile.autoconnect,
        Message::Wifi(WifiMessage::ToggleAutoconnect(
            profile.uuid.clone(),
            !profile.autoconnect,
        )),
        p,
    )
}
