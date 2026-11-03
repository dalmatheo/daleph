use super::icons::{bt_device_icon, icon_bluetooth, icon_trash, tinted_svg};
use super::messages::SystemMessage;
use super::palette::Palette;
use super::state::SystemState;
use super::widgets::{
    danger_button, empty_state, icon_button, primary_button, secondary_button, section_label,
};
use crate::{ui, Message};
use daleph_system::BluetoothDevice;
use daleph_theme::ThemeConfig;
use iced::alignment::Vertical;
use iced::widget::{column, container, row, text, Space};
use iced::{Element, Length, Padding};

fn empty_bt_copy(available: bool, powered: bool) -> Option<(&'static str, &'static str)> {
    if !available {
        Some((
            "No Bluetooth adapter found",
            "Make sure bluetooth.service is running.",
        ))
    } else if !powered {
        Some((
            "Bluetooth is turned off",
            "Flip the switch above to enable Bluetooth.",
        ))
    } else {
        None
    }
}

pub(super) fn bluetooth_view<'a>(
    theme: &ThemeConfig,
    sys: &'a SystemState,
    p: &Palette,
) -> Element<'a, Message> {
    if let Some((title, sub)) = empty_bt_copy(sys.bluetooth.available, sys.bluetooth.powered) {
        return empty_state(icon_bluetooth(), title, sub, p);
    }
    let list = build_bluetooth_list(sys, p);
    let pad = Padding {
        top: 0.0,
        right: p.px(8.0),
        bottom: 0.0,
        left: 0.0,
    };
    ui::themed_scrollable(
        container(list).width(Length::Fill).padding(pad),
        theme,
        p.alpha,
    )
}

fn build_bluetooth_list<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let busy = sys.busy.is_some();
    let (connected, paired, nearby) = partition_bt_devices(&sys.bluetooth.devices);

    let mut list = column![].spacing(p.px(6.0)).width(Length::Fill);
    list = push_bt_section(list, "Connected", &connected, busy, p);
    list = push_bt_section(list, "Paired devices", &paired, busy, p);
    list = list.push(section_label(
        bt_nearby_heading(sys.bluetooth.discovering, nearby.is_empty()),
        p,
    ));
    for dev in nearby {
        list = list.push(bt_device_card(dev, busy, p));
    }
    list.into()
}

fn partition_bt_devices(
    devices: &[BluetoothDevice],
) -> (
    Vec<&BluetoothDevice>,
    Vec<&BluetoothDevice>,
    Vec<&BluetoothDevice>,
) {
    let connected = devices.iter().filter(|d| d.connected).collect();
    let paired = devices
        .iter()
        .filter(|d| d.paired && !d.connected)
        .collect();
    let nearby = devices
        .iter()
        .filter(|d| !d.paired && !d.connected)
        .collect();
    (connected, paired, nearby)
}

fn push_bt_section<'a>(
    mut list: iced::widget::Column<'a, Message>,
    title: &str,
    devices: &[&BluetoothDevice],
    busy: bool,
    p: &Palette,
) -> iced::widget::Column<'a, Message> {
    if devices.is_empty() {
        return list;
    }
    list = list.push(section_label(title, p));
    for dev in devices {
        list = list.push(bt_device_card(dev, busy, p));
    }
    list
}

fn bt_nearby_heading(discovering: bool, empty: bool) -> &'static str {
    if discovering {
        "Scanning for nearby devices…"
    } else if empty {
        "No nearby devices (click refresh to scan)"
    } else {
        "Nearby devices"
    }
}

fn bt_device_card<'a>(dev: &BluetoothDevice, busy: bool, p: &Palette) -> Element<'a, Message> {
    let (bg, border) = if dev.connected {
        (ui::fade(p.accent, 0.10), ui::fade(p.accent, 0.35))
    } else {
        (p.surface, p.surface_border)
    };
    let style = p.card_style(bg, border);

    container(
        column![
            bt_device_header(dev, p),
            row![
                Space::with_width(Length::Fill),
                bt_device_actions(dev, busy, p)
            ]
            .width(Length::Fill)
            .align_y(Vertical::Center),
        ]
        .spacing(p.px(6.0)),
    )
    .width(Length::Fill)
    .padding([p.px(8.0), p.px(10.0)])
    .style(move |_theme| style)
    .into()
}

fn bt_device_header<'a>(dev: &BluetoothDevice, p: &Palette) -> Element<'a, Message> {
    let icon_color = if dev.connected { p.accent } else { p.secondary };
    row![
        tinted_svg(bt_device_icon(dev), p.px(16.0), icon_color),
        column![
            text(dev.name.clone())
                .size(p.px(13.0))
                .font(ui::font_medium())
                .shaping(text::Shaping::Advanced)
                .wrapping(text::Wrapping::None)
                .color(p.fg),
            text(bt_device_subtitle(dev))
                .size(p.px(11.0))
                .shaping(text::Shaping::Advanced)
                .wrapping(text::Wrapping::None)
                .color(if dev.connected { p.accent } else { p.muted_fg }),
        ]
        .spacing(1)
        .width(Length::Fill),
    ]
    .spacing(p.px(8.0))
    .align_y(Vertical::Center)
    .into()
}

fn bt_device_subtitle(dev: &BluetoothDevice) -> String {
    let mut sub = Vec::new();
    if dev.connected {
        sub.push("Connected".to_string());
    } else if dev.paired {
        sub.push("Paired".to_string());
    }
    if let Some(bat) = dev.battery {
        sub.push(format!("Battery {bat}%"));
    }
    if sub.is_empty() {
        sub.push(dev.address.clone());
    }
    sub.join(" · ")
}

fn bt_device_actions<'a>(dev: &BluetoothDevice, busy: bool, p: &Palette) -> Element<'a, Message> {
    let mut actions = row![bt_primary_action(dev, busy, p)]
        .spacing(p.px(4.0))
        .align_y(Vertical::Center);
    if dev.paired || dev.connected {
        let trust_msg = (!busy)
            .then(|| Message::System(SystemMessage::BtToggleTrust(dev.path.clone(), !dev.trusted)));
        actions = actions
            .push(secondary_button(
                if dev.trusted { "Trusted" } else { "Trust" },
                trust_msg,
                p,
            ))
            .push(icon_button(
                tinted_svg(icon_trash(), p.px(13.0), p.danger),
                (!busy).then(|| Message::System(SystemMessage::BtRemove(dev.path.clone()))),
                p,
            ));
    }
    actions.into()
}

fn bt_primary_action<'a>(dev: &BluetoothDevice, busy: bool, p: &Palette) -> Element<'a, Message> {
    if dev.connected {
        danger_button(
            "Disconnect",
            (!busy).then(|| Message::System(SystemMessage::BtDisconnect(dev.path.clone()))),
            p,
        )
    } else if dev.paired {
        secondary_button(
            "Connect",
            (!busy).then(|| Message::System(SystemMessage::BtConnect(dev.path.clone()))),
            p,
        )
    } else {
        primary_button(
            "Pair",
            (!busy).then(|| Message::System(SystemMessage::BtPairAndConnect(dev.path.clone()))),
            p,
        )
    }
}
