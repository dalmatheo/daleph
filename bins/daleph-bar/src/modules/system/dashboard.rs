use super::super::wifi::{self, WifiMessage, WifiState};
use super::icons::{icon_bell, icon_bluetooth, icon_keyboard, icon_sun, icon_volume};
use super::messages::SystemMessage;
use super::palette::{percent_str, short_device_name, Palette};
use super::slider::{slider_row, SliderSpec};
use super::state::SystemState;
use super::tile::{quick_tile, TileSpec};
use crate::Message;
use daleph_wifi::ConnectionState;
use iced::widget::{column, container, row};
use iced::{Element, Length};

pub(super) fn dashboard_view<'a>(
    sys: &'a SystemState,
    wifi_state: &'a WifiState,
    p: &Palette,
) -> Element<'a, Message> {
    let tiles = column![
        row![wifi_tile(wifi_state, p), bluetooth_tile(sys, p)]
            .spacing(p.px(8.0))
            .width(Length::Fill),
        row![sound_tile(sys, p), notifications_tile(sys, p)]
            .spacing(p.px(8.0))
            .width(Length::Fill),
    ]
    .spacing(p.px(8.0))
    .width(Length::Fill);

    let mut body = column![tiles].spacing(p.px(10.0)).width(Length::Fill);
    if let Some(card) = sliders_card(sys, p) {
        body = body.push(card);
    }
    body.into()
}

fn wifi_tile<'a>(wifi_state: &WifiState, p: &Palette) -> Element<'a, Message> {
    let (icon, _, _) = wifi::status_svg_icon(&wifi_state.status);
    let active = wifi_state.status.enabled
        && matches!(
            wifi_state.status.state,
            ConnectionState::Connected | ConnectionState::Connecting(_)
        );
    let subtitle = wifi_subtitle(wifi_state);
    quick_tile(
        TileSpec {
            icon,
            title: "Wi-Fi",
            subtitle: &subtitle,
            active: active || wifi_state.status.enabled,
            on_toggle: wifi_state
                .status
                .available
                .then_some(Message::Wifi(WifiMessage::ToggleRadio)),
            on_open: Some(Message::System(SystemMessage::ShowWifi)),
        },
        p,
    )
}

fn wifi_subtitle(wifi_state: &WifiState) -> String {
    match &wifi_state.status.state {
        ConnectionState::Connected => wifi_state
            .status
            .active
            .as_ref()
            .map(|a| a.ssid.clone())
            .unwrap_or_else(|| "Connected".into()),
        ConnectionState::Connecting(s) => format!("Connecting {s}…"),
        ConnectionState::Disabled => "Off".into(),
        ConnectionState::Disconnected => "Not connected".into(),
        ConnectionState::Unavailable => {
            if wifi_state.status.ethernet_connected {
                "Ethernet".into()
            } else {
                "Unavailable".into()
            }
        }
    }
}

fn bluetooth_tile<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let subtitle = bluetooth_subtitle(sys);
    quick_tile(
        TileSpec {
            icon: icon_bluetooth(),
            title: "Bluetooth",
            subtitle: &subtitle,
            active: sys.bluetooth.powered,
            on_toggle: sys
                .bluetooth
                .available
                .then_some(Message::System(SystemMessage::BtTogglePower)),
            on_open: Some(Message::System(SystemMessage::ShowBluetooth)),
        },
        p,
    )
}

fn bluetooth_subtitle(sys: &SystemState) -> String {
    let connected = sys.bluetooth.connected_count();
    if !sys.bluetooth.available {
        "Unavailable".into()
    } else if !sys.bluetooth.powered {
        "Off".into()
    } else if connected == 1 {
        sys.bluetooth
            .first_connected_name()
            .unwrap_or("Connected")
            .to_string()
    } else if connected > 1 {
        format!("{connected} connected")
    } else {
        "On".into()
    }
}

fn sound_tile<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let out_pct = (sys.audio.output_volume * 100.0).round() as u32;
    let subtitle = if !sys.audio.available {
        "Unavailable".into()
    } else if sys.audio.output_muted {
        format!("Muted · {out_pct}%")
    } else if let Some(sink) = sys.audio.active_sink_label() {
        format!("{out_pct}% · {}", short_device_name(sink, 13))
    } else {
        format!("{out_pct}%")
    };
    quick_tile(
        TileSpec {
            icon: icon_volume(sys.audio.output_volume, sys.audio.output_muted),
            title: "Sound",
            subtitle: &subtitle,
            active: sys.audio.available && !sys.audio.output_muted,
            on_toggle: sys
                .audio
                .available
                .then_some(Message::System(SystemMessage::OutputMuteToggle)),
            on_open: sys
                .audio
                .available
                .then_some(Message::System(SystemMessage::ShowAudio)),
        },
        p,
    )
}

fn notifications_tile<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let avail = sys.notifications.available;
    let dnd = sys.notifications.dnd;
    let subtitle = notifications_subtitle(sys);
    quick_tile(
        TileSpec {
            icon: icon_bell(dnd),
            title: "Notifications",
            subtitle: &subtitle,
            active: avail && !dnd,
            on_toggle: avail.then_some(Message::System(SystemMessage::ToggleDnd)),
            on_open: Some(Message::System(SystemMessage::ShowNotifications)),
        },
        p,
    )
}

fn notifications_subtitle(sys: &SystemState) -> String {
    let unread = sys.notifications.unread_count();
    let total = sys.notifications.items.len();
    if !sys.notifications.available {
        "Other daemon active".into()
    } else if sys.notifications.dnd && unread > 0 {
        format!("DND · {unread} unread")
    } else if sys.notifications.dnd {
        "Do Not Disturb".into()
    } else if unread > 0 {
        format!("{unread} unread")
    } else if total > 0 {
        format!("{total} recent")
    } else {
        "No notifications".into()
    }
}

fn sliders_card<'a>(sys: &SystemState, p: &Palette) -> Option<Element<'a, Message>> {
    if !sys.brightness.available && !sys.keyboard_backlight.available {
        return None;
    }
    let mut sliders = column![].spacing(p.px(10.0)).width(Length::Fill);
    if sys.brightness.available {
        sliders = sliders.push(brightness_slider(sys, p));
    }
    if sys.keyboard_backlight.available {
        sliders = sliders.push(kbd_backlight_slider(sys, p));
    }
    let style = p.card_style(p.surface, p.surface_border);
    Some(
        container(sliders)
            .width(Length::Fill)
            .padding([p.px(10.0), p.px(12.0)])
            .style(move |_theme| style)
            .into(),
    )
}

fn brightness_slider<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let pct = sys.brightness.percent.round() as u32;
    slider_row(
        SliderSpec {
            icon: icon_sun(),
            active: true,
            on_icon_click: None,
            range: 5.0..=100.0,
            value: sys.brightness.percent.round().clamp(5.0, 100.0),
            on_change: |v| Message::System(SystemMessage::BrightnessChanged(v)),
            readout: percent_str(pct),
        },
        p,
    )
}

fn kbd_backlight_slider<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let kbd = &sys.keyboard_backlight;
    let on = kbd.current > 0;
    let pct = kbd.percent().round() as u32;
    slider_row(
        SliderSpec {
            icon: icon_keyboard(),
            active: on,
            on_icon_click: Some(Message::System(SystemMessage::KeyboardBacklightToggle)),
            range: 0.0..=(kbd.max as f32),
            value: (kbd.current as f32).clamp(0.0, kbd.max as f32),
            on_change: |v: f32| {
                Message::System(SystemMessage::KeyboardBacklightChanged(v.round() as u32))
            },
            readout: if on { percent_str(pct) } else { "Off" },
        },
        p,
    )
}
