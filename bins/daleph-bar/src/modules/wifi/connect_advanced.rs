use super::connect::choice_row_block;
use super::messages::WifiMessage;
use super::palette::Palette;
use super::state::ConnectForm;
use super::widgets::{field_block, styled_input, toggle_row};
use crate::Message;
use daleph_wifi::{IpMethod, MacMode, WifiBand};
use iced::widget::{column, container};
use iced::{Element, Length};

pub(super) fn advanced_options_card<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    let mut adv = column![
        toggle_row(
            "Hidden network",
            form.req.hidden,
            Message::Wifi(WifiMessage::FormToggleHidden),
            p,
        ),
        radio_choice_fields(form, p),
        bssid_pin_section(form, p),
        advanced_ip_fields(form, p),
    ]
    .spacing(10);

    let style = p.card_style(p.surface, p.surface_border);
    adv = adv.width(Length::Fill);
    container(adv)
        .width(Length::Fill)
        .padding([10, 10])
        .style(move |_theme| style)
        .into()
}

fn radio_choice_fields<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    column![
        choice_row_block(
            "Frequency Band",
            &WifiBand::ALL,
            |b| b.label(),
            |b| form.req.band == b,
            |b| Message::Wifi(WifiMessage::FormBand(b)),
            p,
        ),
        choice_row_block(
            "MAC Address",
            &MacMode::ALL,
            |m| m.label(),
            |m| form.req.mac_mode == m,
            |m| Message::Wifi(WifiMessage::FormMacMode(m)),
            p,
        ),
    ]
    .spacing(10)
    .into()
}

fn bssid_pin_section<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    let mut col = column![toggle_row(
        "Pin to specific BSSID",
        form.pin_bssid,
        Message::Wifi(WifiMessage::FormTogglePinBssid),
        p,
    )]
    .spacing(10);

    if form.pin_bssid {
        let bssid = form.req.bssid.as_deref().unwrap_or("");
        col = col.push(
            styled_input("AA:BB:CC:DD:EE:FF", bssid, false, p)
                .on_input(|s| Message::Wifi(WifiMessage::FormBssid(s))),
        );
    }
    col.into()
}

fn advanced_ip_fields<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    let mut col = column![
        toggle_row(
            "Metered connection",
            form.req.metered,
            Message::Wifi(WifiMessage::FormToggleMetered),
            p,
        ),
        choice_row_block(
            "IPv4 Configuration",
            &IpMethod::ALL,
            |m| m.label(),
            |m| form.req.ip_method == m,
            |m| Message::Wifi(WifiMessage::FormIpMethod(m)),
            p,
        ),
    ]
    .spacing(10);

    if form.req.ip_method == IpMethod::Manual {
        col = col.push(static_ip_inputs(form, p));
    }
    col.push(dns_field(form, p)).into()
}

fn dns_field<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    let label = if form.req.ip_method == IpMethod::Manual {
        "DNS Servers"
    } else {
        "Custom DNS (optional, overrides DHCP)"
    };
    field_block(
        label,
        styled_input("1.1.1.1, 8.8.8.8", &form.req.dns, false, p)
            .on_input(|s| Message::Wifi(WifiMessage::FormDns(s)))
            .into(),
        p,
    )
}

fn static_ip_inputs<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    column![
        field_block(
            "Static IP / Prefix",
            styled_input("192.168.1.50/24", &form.req.static_ip, false, p)
                .on_input(|s| Message::Wifi(WifiMessage::FormStaticIp(s)))
                .into(),
            p,
        ),
        field_block(
            "Gateway",
            styled_input("192.168.1.1", &form.req.gateway, false, p)
                .on_input(|s| Message::Wifi(WifiMessage::FormGateway(s)))
                .into(),
            p,
        ),
    ]
    .spacing(10)
    .into()
}
