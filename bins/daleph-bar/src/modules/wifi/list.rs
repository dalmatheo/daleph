use super::icons::{icon_lock, icon_sliders, icon_wifi_off, signal_icon, tinted_svg};
use super::messages::WifiMessage;
use super::palette::Palette;
use super::state::WifiState;
use super::widgets::{
    badge, danger_button, empty_state, flat_hover_button, icon_button, secondary_button,
};
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use daleph_wifi::{AccessPoint, ActiveConnection};
use iced::alignment::Vertical;
use iced::widget::{button, column, container, row, text};
use iced::{Element, Length};

pub(super) fn networks_view<'a>(
    theme: &ThemeConfig,
    state: &'a WifiState,
    p: &Palette,
) -> Element<'a, Message> {
    if !state.status.available {
        let sub = if state.status.ethernet_connected {
            "Ethernet is currently connected."
        } else {
            "Check that NetworkManager is running."
        };
        return empty_state(icon_wifi_off(), "No Wi-Fi adapter found", sub, p);
    }

    if !state.status.enabled {
        return empty_state(
            icon_wifi_off(),
            "Wi-Fi is turned off",
            "Flip the switch above to enable Wi-Fi and scan for networks.",
            p,
        );
    }

    let list = build_networks_list(state, p);
    ui::themed_scrollable(list, theme, p.alpha)
}

fn build_networks_list<'a>(state: &'a WifiState, p: &Palette) -> Element<'a, Message> {
    let mut list = column![].spacing(6);
    if let Some(active) = &state.status.active {
        list = list.push(connected_card(active, state.busy.is_some(), p));
    }

    let available: Vec<&AccessPoint> = state.networks.iter().filter(|ap| !ap.in_use).collect();
    list = list.push(networks_section_header(
        state.scanning,
        available.is_empty(),
        p,
    ));
    for ap in available {
        list = list.push(access_point_row(ap, state.busy.is_some(), p));
    }
    list.into()
}

fn networks_section_header<'a>(scanning: bool, empty: bool, p: &Palette) -> Element<'a, Message> {
    let label = if scanning {
        "Scanning for networks…"
    } else if empty {
        "No other networks found"
    } else {
        "Available networks"
    };
    container(
        text(label)
            .size(11)
            .font(ui::font_semibold())
            .shaping(text::Shaping::Advanced)
            .color(p.muted_fg),
    )
    .padding([4, 4])
    .into()
}

fn connected_card<'a>(active: &ActiveConnection, busy: bool, p: &Palette) -> Element<'a, Message> {
    let actions = row![
        secondary_button("Details", Some(Message::Wifi(WifiMessage::ShowDetails)), p),
        danger_button(
            "Disconnect",
            (!busy).then_some(Message::Wifi(WifiMessage::Disconnect)),
            p,
        ),
    ]
    .spacing(6);

    let style = p.card_style(ui::fade(p.accent, 0.10), ui::fade(p.accent, 0.35));
    container(column![connected_header(active, p), actions].spacing(8))
        .width(Length::Fill)
        .padding([10, 10])
        .style(move |_theme| style)
        .into()
}

fn connected_header<'a>(active: &ActiveConnection, p: &Palette) -> Element<'a, Message> {
    row![
        tinted_svg(signal_icon(active.signal), p.px(18.0), p.accent),
        column![
            row![
                text(active.ssid.clone())
                    .size(p.px(13.0))
                    .font(ui::font_semibold())
                    .shaping(text::Shaping::Advanced)
                    .wrapping(text::Wrapping::None)
                    .color(p.fg),
                badge("Connected", p.accent, ui::fade(p.accent, 0.18), p),
            ]
            .spacing(p.px(6.0))
            .align_y(Vertical::Center),
            text(connected_meta(active))
                .size(p.px(11.0))
                .shaping(text::Shaping::Advanced)
                .wrapping(text::Wrapping::None)
                .color(p.secondary),
        ]
        .spacing(2)
        .width(Length::Fill),
    ]
    .spacing(p.px(10.0))
    .align_y(Vertical::Center)
    .into()
}

fn connected_meta(active: &ActiveConnection) -> String {
    let mut parts = vec![format!("{}%", active.signal)];
    if let Some(band) = active.band_label() {
        parts.push(band.into());
    }
    if let Some(rate) = active.rate_mbps {
        parts.push(format!("{rate} Mbps"));
    }
    if let Some(ip) = &active.ipv4 {
        let short_ip = ip.split('/').next().unwrap_or(ip);
        parts.push(short_ip.into());
    }
    parts.join(" · ")
}

fn access_point_row<'a>(ap: &AccessPoint, busy: bool, p: &Palette) -> Element<'a, Message> {
    let main_btn = ap_main_button(ap, busy, p);
    if ap.saved {
        let cfg_btn = icon_button(
            tinted_svg(icon_sliders(), 13.0, p.secondary),
            (!busy).then(|| Message::Wifi(WifiMessage::OpenConnectForm(ap.clone()))),
            p,
        );
        row![main_btn, cfg_btn]
            .spacing(4)
            .align_y(Vertical::Center)
            .into()
    } else {
        main_btn
    }
}

fn ap_main_button<'a>(ap: &AccessPoint, busy: bool, p: &Palette) -> Element<'a, Message> {
    let sig_color = if ap.signal >= 65 { p.fg } else { p.secondary };
    let content = row![
        tinted_svg(signal_icon(ap.signal), p.px(16.0), sig_color),
        ap_title_col(ap, p),
        ap_right_meta(ap, p),
    ]
    .spacing(p.px(10.0))
    .align_y(Vertical::Center);

    let mut btn = button(content)
        .width(Length::Fill)
        .padding([p.px(7.0), p.px(10.0)])
        .style(flat_hover_button(p.accent, p.fg, p.radius, p.alpha));
    if let Some(m) = ap_click_message(ap, busy) {
        btn = btn.on_press(m);
    }
    btn.into()
}

fn ap_title_col<'a>(ap: &AccessPoint, p: &Palette) -> Element<'a, Message> {
    column![
        text(ap.ssid.clone())
            .size(p.px(13.0))
            .font(ui::font_medium())
            .shaping(text::Shaping::Advanced)
            .wrapping(text::Wrapping::None)
            .color(p.fg),
        text(ap_subtitle(ap))
            .size(p.px(11.0))
            .shaping(text::Shaping::Advanced)
            .wrapping(text::Wrapping::None)
            .color(p.muted_fg),
    ]
    .spacing(1)
    .width(Length::Fill)
    .into()
}

fn ap_click_message(ap: &AccessPoint, busy: bool) -> Option<Message> {
    if busy {
        None
    } else if let Some(profile) = &ap.saved_profile {
        Some(Message::Wifi(WifiMessage::ConnectSaved(profile.clone())))
    } else {
        Some(Message::Wifi(WifiMessage::OpenConnectForm(ap.clone())))
    }
}

fn ap_subtitle(ap: &AccessPoint) -> String {
    let mut parts = vec![ap.security.short_label().to_string()];
    if let Some(band) = ap.band_label() {
        parts.push(band.into());
    }
    if ap.saved {
        parts.push("Saved".into());
    }
    parts.join(" · ")
}

fn ap_right_meta<'a>(ap: &AccessPoint, p: &Palette) -> Element<'a, Message> {
    let mut meta = row![].spacing(p.px(6.0)).align_y(Vertical::Center);
    if ap.security.needs_password() {
        meta = meta.push(tinted_svg(icon_lock(), p.px(12.0), p.muted_fg));
    }
    meta.push(
        text(format!("{}%", ap.signal))
            .size(p.px(11.0))
            .font(ui::font_medium())
            .color(p.muted_fg),
    )
    .into()
}
