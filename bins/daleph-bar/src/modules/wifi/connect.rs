use super::connect_advanced::advanced_options_card;
use super::icons::{icon_eye, tinted_svg};
use super::messages::WifiMessage;
use super::palette::Palette;
use super::state::{ConnectForm, WifiState};
use super::widgets::{
    choice_pill, field_block, flat_hover_button, icon_button, primary_button, secondary_button,
    styled_input, toggle_row,
};
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use daleph_wifi::{EapMethod, Phase2Auth, SecurityKind};
use iced::alignment::Vertical;
use iced::widget::{button, column, row, text, Space};
use iced::{Element, Length, Padding};

pub(super) fn connect_form_view<'a>(
    theme: &ThemeConfig,
    state: &WifiState,
    form: &'a ConnectForm,
    p: &Palette,
) -> Element<'a, Message> {
    let fields = build_connect_fields(form, p);
    let scroll = ui::themed_scrollable(
        fields.padding(Padding {
            top: 0.0,
            right: 6.0,
            bottom: 4.0,
            left: 0.0,
        }),
        theme,
        p.alpha,
    );
    column![scroll, form_actions_row(state.busy.is_some(), form, p)]
        .spacing(10)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn build_connect_fields<'a>(form: &ConnectForm, p: &Palette) -> iced::widget::Column<'a, Message> {
    let mut fields = column![].spacing(10);
    if form.editable_ssid {
        fields = fields.push(ssid_field(form, p));
    }
    fields = fields.push(security_selector(form, p));
    if form.req.security == SecurityKind::Enterprise {
        fields = fields.push(enterprise_fields(form, p));
    }
    if form.req.security.needs_password() {
        fields = fields.push(password_field(form, p));
    }
    fields = fields
        .push(toggle_row(
            "Connect automatically",
            form.req.autoconnect,
            Message::Wifi(WifiMessage::FormToggleAutoconnect),
            p,
        ))
        .push(advanced_toggle_button(form.show_advanced, p));
    if form.show_advanced {
        fields = fields.push(advanced_options_card(form, p));
    }
    fields
}

fn security_selector<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    choice_row_block(
        "Security",
        &SecurityKind::ALL,
        |s| s.short_label(),
        |s| form.req.security == s,
        |s| Message::Wifi(WifiMessage::FormSecurity(s)),
        p,
    )
}

fn ssid_field<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    field_block(
        "Network name (SSID)",
        styled_input("Enter network name", &form.req.ssid, false, p)
            .on_input(|s| Message::Wifi(WifiMessage::FormSsid(s)))
            .on_submit(Message::Wifi(WifiMessage::SubmitConnect))
            .into(),
        p,
    )
}

pub(super) fn choice_row_block<'a, T: Copy>(
    title: &str,
    items: &[T],
    label: impl Fn(T) -> &'static str,
    is_selected: impl Fn(T) -> bool,
    to_msg: impl Fn(T) -> Message,
    p: &Palette,
) -> Element<'a, Message> {
    let mut r = row![].spacing(4);
    for &item in items {
        r = r.push(choice_pill(label(item), is_selected(item), to_msg(item), p));
    }
    field_block(title, r.into(), p)
}

fn enterprise_fields<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    let mut col = column![choice_row_block(
        "EAP Method",
        &EapMethod::ALL,
        |m| m.label(),
        |m| form.req.eap_method == m,
        |m| Message::Wifi(WifiMessage::FormEapMethod(m)),
        p,
    )]
    .spacing(10);

    if form.req.eap_method.uses_phase2() {
        col = col.push(choice_row_block(
            "Inner Auth (Phase 2)",
            &Phase2Auth::ALL,
            |a| a.label(),
            |a| form.req.phase2_auth == a,
            |a| Message::Wifi(WifiMessage::FormPhase2Auth(a)),
            p,
        ));
    }

    col.push(enterprise_identity_inputs(form, p)).into()
}

fn enterprise_identity_inputs<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    let id_input = styled_input("user@domain.com", &form.req.identity, false, p)
        .on_input(|s| Message::Wifi(WifiMessage::FormIdentity(s)))
        .on_submit(Message::Wifi(WifiMessage::SubmitConnect));
    let anon_input = styled_input(
        "anonymous@domain.com",
        &form.req.anonymous_identity,
        false,
        p,
    )
    .on_input(|s| Message::Wifi(WifiMessage::FormAnonymousIdentity(s)));
    let ca_input = styled_input("/etc/ssl/certs/ca.pem", &form.req.ca_cert, false, p)
        .on_input(|s| Message::Wifi(WifiMessage::FormCaCert(s)));

    column![
        field_block("Identity (Username)", id_input.into(), p),
        field_block("Anonymous Identity (optional)", anon_input.into(), p),
        field_block("CA Certificate Path (optional)", ca_input.into(), p),
    ]
    .spacing(10)
    .into()
}

fn password_field<'a>(form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    let placeholder = match form.req.security {
        SecurityKind::Wep => "WEP key",
        SecurityKind::Enterprise => "Account password",
        _ => "Wi-Fi password (min. 8 chars)",
    };
    let pw_row = row![
        styled_input(placeholder, &form.req.password, !form.show_password, p)
            .on_input(|s| Message::Wifi(WifiMessage::FormPassword(s)))
            .on_submit(Message::Wifi(WifiMessage::SubmitConnect)),
        icon_button(
            tinted_svg(icon_eye(form.show_password), 15.0, p.secondary),
            Some(Message::Wifi(WifiMessage::FormToggleShowPassword)),
            p,
        ),
    ]
    .spacing(6)
    .align_y(Vertical::Center);
    field_block("Password", pw_row.into(), p)
}

fn advanced_toggle_button<'a>(open: bool, p: &Palette) -> Element<'a, Message> {
    let arrow = if open { "▾" } else { "▸" };
    button(
        row![
            text(arrow)
                .size(13)
                .shaping(text::Shaping::Advanced)
                .color(p.accent),
            text("Advanced options")
                .size(12)
                .font(ui::font_semibold())
                .shaping(text::Shaping::Advanced)
                .color(p.secondary),
        ]
        .spacing(6)
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .padding([6, 4])
    .on_press(Message::Wifi(WifiMessage::FormToggleAdvanced))
    .style(flat_hover_button(p.accent, p.secondary, p.radius, p.alpha))
    .into()
}

fn form_actions_row<'a>(busy: bool, form: &ConnectForm, p: &Palette) -> Element<'a, Message> {
    let can_submit = !busy && !form.req.ssid.trim().is_empty();
    row![
        secondary_button("Cancel", Some(Message::Wifi(WifiMessage::ShowNetworks)), p),
        Space::new(Length::Fill, Length::Shrink),
        primary_button(
            if busy { "Connecting…" } else { "Connect" },
            can_submit.then_some(Message::Wifi(WifiMessage::SubmitConnect)),
            p,
        ),
    ]
    .align_y(Vertical::Center)
    .into()
}
