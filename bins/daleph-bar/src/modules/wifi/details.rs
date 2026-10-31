use super::icons::icon_wifi_empty;
use super::messages::WifiMessage;
use super::palette::Palette;
use super::state::WifiState;
use super::widgets::{danger_button, empty_state, secondary_button};
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use daleph_wifi::ActiveConnection;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, row, text, Space};
use iced::{Element, Length};

pub(super) fn details_view<'a>(
    theme: &ThemeConfig,
    state: &WifiState,
    p: &Palette,
) -> Element<'a, Message> {
    let Some(active) = &state.status.active else {
        return empty_state(
            icon_wifi_empty(),
            "Not connected",
            "Select a network to view details.",
            p,
        );
    };

    let style = p.card_style(p.surface, p.surface_border);
    let card = container(build_detail_rows(active, state.status.device.as_deref(), p))
        .width(Length::Fill)
        .padding([10, 12])
        .style(move |_theme| style);

    column![
        ui::themed_scrollable(card, theme, p.alpha),
        details_actions(active, state.busy.is_some(), p),
    ]
    .spacing(10)
    .into()
}

fn build_detail_rows<'a>(
    active: &ActiveConnection,
    device: Option<&str>,
    p: &Palette,
) -> Element<'a, Message> {
    let mut rows = column![
        kv_row("Network (SSID)", &active.ssid, p),
        kv_row("Security", &active.security_raw, p),
        kv_row("Signal", &format!("{}%", active.signal), p),
        kv_row("Band / Channel", &band_channel_label(active), p),
    ]
    .spacing(6);

    if let Some(rate) = active.rate_mbps {
        rows = rows.push(kv_row("Link Speed", &format!("{rate} Mbit/s"), p));
    }
    if let Some(dev) = device {
        rows = rows.push(kv_row("Interface", dev, p));
    }
    rows = push_network_address_rows(rows, active, p);
    rows.into()
}

fn push_network_address_rows<'a>(
    mut rows: iced::widget::Column<'a, Message>,
    active: &ActiveConnection,
    p: &Palette,
) -> iced::widget::Column<'a, Message> {
    if let Some(ip) = &active.ipv4 {
        rows = rows.push(kv_row("IPv4 Address", ip, p));
    }
    if let Some(gw) = &active.gateway {
        rows = rows.push(kv_row("Gateway", gw, p));
    }
    if !active.dns.is_empty() {
        rows = rows.push(kv_row("DNS", &active.dns.join(", "), p));
    }
    if !active.bssid.is_empty() {
        rows = rows.push(kv_row("BSSID", &active.bssid, p));
    }
    if let Some(mac) = &active.mac {
        rows = rows.push(kv_row("Device MAC", mac, p));
    }
    rows
}

fn band_channel_label(active: &ActiveConnection) -> String {
    match (active.band_label(), active.channel, active.frequency_mhz) {
        (Some(band), Some(ch), Some(mhz)) => format!("{band} · Ch {ch} ({mhz} MHz)"),
        (Some(band), Some(ch), None) => format!("{band} · Ch {ch}"),
        (Some(band), None, _) => band.to_string(),
        _ => "—".to_string(),
    }
}

fn details_actions<'a>(active: &ActiveConnection, busy: bool, p: &Palette) -> Element<'a, Message> {
    row![
        secondary_button(
            "Disconnect",
            (!busy).then_some(Message::Wifi(WifiMessage::Disconnect)),
            p,
        ),
        Space::new(Length::Fill, Length::Shrink),
        danger_button(
            "Forget network",
            (!busy).then(|| Message::Wifi(WifiMessage::Forget(active.connection_name.clone()))),
            p,
        ),
    ]
    .into()
}

fn kv_row<'a>(key: &str, value: &str, p: &Palette) -> Element<'a, Message> {
    row![
        text(key.to_string())
            .size(12)
            .shaping(text::Shaping::Advanced)
            .color(p.muted_fg)
            .width(Length::FillPortion(2)),
        container(
            text(value.to_string())
                .size(12)
                .font(ui::font_medium())
                .shaping(text::Shaping::Advanced)
                .color(p.fg),
        )
        .width(Length::FillPortion(3))
        .align_x(Horizontal::Right),
    ]
    .align_y(Vertical::Center)
    .into()
}
