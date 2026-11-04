use super::super::wifi;
use super::super::{Module, ViewContext};
use super::icons::{icon_battery, icon_bell, icon_bluetooth, icon_power, icon_volume, tinted_svg};
use super::messages::SystemMessage;
use super::palette::percent_str;
use crate::animation::{mix, AnimId, Animator, HoverId};
use crate::{ui, Message};
use daleph_system::BatteryStatus;
use daleph_theme::ThemeConfig;
use iced::alignment::Vertical;
use iced::mouse::Interaction;
use iced::widget::{container, mouse_area, row, text};
use iced::{Border, Color, Element, Length};

#[derive(Debug, Default)]
pub struct SystemModule;

impl SystemModule {
    pub fn new() -> Self {
        Self
    }
}

impl Module for SystemModule {
    fn update(&mut self, _message: &Message) -> bool {
        false
    }

    fn view(&self, ctx: &ViewContext<'_>) -> Element<'_, Message> {
        let theme = ctx.theme;
        let height = ui::item_height(theme);
        let radius = ui::pill_radius(height);
        let (bg, border_color) = capsule_colors(theme, ctx.anim);
        let items = build_pill_items(ctx, height);
        let pad_x = ui::s(theme, 10.0).max(8.0);

        let pill = container(items)
            .height(Length::Fixed(height))
            .padding([0.0, pad_x])
            .align_y(Vertical::Center)
            .style(move |_theme| container::Style {
                background: Some(bg.into()),
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius: radius.into(),
                },
                ..container::Style::default()
            });

        mouse_area(pill)
            .on_press(Message::System(SystemMessage::TogglePopup(ctx.bar_idx)))
            .on_enter(Message::BarHover(ctx.bar_idx, HoverId::System, true))
            .on_exit(Message::BarHover(ctx.bar_idx, HoverId::System, false))
            .interaction(Interaction::Pointer)
            .into()
    }
}

fn capsule_colors(theme: &ThemeConfig, anim: &Animator) -> (Color, Color) {
    let accent = Color {
        a: 1.0,
        ..ui::iced_color(theme.accent)
    };
    let capsule_bg = ui::iced_color(theme.muted.with_opacity(0.45));
    let capsule_border = ui::iced_color(theme.muted.with_opacity(0.75));
    let hover_t = anim.hover(HoverId::System);
    let open_t = anim.value(AnimId::SystemOpen);
    let highlight = (ui::OPEN_TINT_ALPHA * open_t).max(ui::HOVER_ALPHA * hover_t);
    let bg = if highlight > 0.01 {
        mix(capsule_bg, Color { a: 0.35, ..accent }, highlight / 0.25)
    } else {
        capsule_bg
    };
    let border = if open_t > 0.01 {
        mix(capsule_border, Color { a: 0.65, ..accent }, open_t)
    } else {
        capsule_border
    };
    (bg, border)
}

#[derive(Clone, Copy)]
struct PillStyle {
    icon_px: f32,
    font_sz: f32,
    accent: Color,
    fg: Color,
    muted_fg: Color,
}

fn pill_style(theme: &ThemeConfig, height: f32) -> PillStyle {
    PillStyle {
        icon_px: (ui::icon_size(theme) * 0.84).round().clamp(15.0, 32.0),
        font_sz: (height * 0.44).round().max(11.0),
        accent: Color {
            a: 1.0,
            ..ui::iced_color(theme.accent)
        },
        fg: ui::iced_color(theme.foreground),
        muted_fg: ui::iced_color(theme.foreground.with_opacity(0.45)),
    }
}

fn build_pill_items<'a>(ctx: &ViewContext<'_>, height: f32) -> Element<'a, Message> {
    let (theme, sys) = (ctx.theme, ctx.system);
    let st = pill_style(theme, height);
    let mut items = row![wifi_pill_item(&ctx.wifi.status, st)]
        .spacing(ui::s(theme, 7.0))
        .align_y(Vertical::Center);

    if sys.bluetooth.available {
        items = items.push(bluetooth_pill_item(&sys.bluetooth, st));
    }
    if sys.audio.available {
        items = items.push(audio_pill_item(&sys.audio, st));
    }
    if let Some(notif) = notifications_pill_item(&sys.notifications, st) {
        items = items.push(notif);
    }
    if let Some(bat) = sys.battery {
        items = items.push(battery_pill_item(bat, st));
    }
    let power_px = (st.icon_px - 2.0).max(13.0);
    items
        .push(tinted_svg(icon_power(), power_px, st.muted_fg))
        .into()
}

fn audio_pill_item<'a>(audio: &daleph_system::AudioStatus, st: PillStyle) -> Element<'a, Message> {
    let color = if audio.output_muted {
        st.muted_fg
    } else {
        st.fg
    };
    let icon = icon_volume(audio.output_volume, audio.output_muted);
    tinted_svg(icon, st.icon_px, color)
}

fn wifi_pill_item<'a>(wifi: &daleph_wifi::WifiStatus, st: PillStyle) -> Element<'a, Message> {
    let (handle, is_accent, is_active) = wifi::status_svg_icon(wifi);
    let color = if is_accent {
        st.accent
    } else if is_active {
        st.fg
    } else {
        st.muted_fg
    };
    tinted_svg(handle, st.icon_px, color)
}

fn bluetooth_pill_item<'a>(
    bt: &daleph_system::BluetoothStatus,
    st: PillStyle,
) -> Element<'a, Message> {
    let color = if bt.connected_count() > 0 {
        st.accent
    } else if bt.powered {
        st.fg
    } else {
        st.muted_fg
    };
    tinted_svg(icon_bluetooth(), st.icon_px, color)
}

fn notifications_pill_item<'a>(
    notif: &daleph_system::NotificationsStatus,
    st: PillStyle,
) -> Option<Element<'a, Message>> {
    if !notif.available {
        return None;
    }
    if notif.dnd {
        return Some(tinted_svg(icon_bell(true), st.icon_px, st.muted_fg));
    }
    let unread = notif.unread_count();
    if unread == 0 {
        return None;
    }
    Some(
        row![
            tinted_svg(icon_bell(false), st.icon_px, st.accent),
            text(unread.to_string())
                .size(st.font_sz)
                .font(ui::font_semibold())
                .color(st.accent),
        ]
        .spacing(3)
        .align_y(Vertical::Center)
        .into(),
    )
}

fn battery_pill_item<'a>(bat: BatteryStatus, st: PillStyle) -> Element<'a, Message> {
    let color = if bat.charging {
        st.accent
    } else if bat.percent <= 15 {
        Color::from_rgb(0.953, 0.545, 0.659)
    } else {
        st.fg
    };
    row![
        tinted_svg(icon_battery(bat.charging), st.icon_px, color),
        text(percent_str(bat.percent as u32))
            .size(st.font_sz)
            .font(ui::font_medium())
            .color(color),
    ]
    .spacing(3)
    .align_y(Vertical::Center)
    .into()
}
