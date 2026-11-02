use super::icons::{icon_battery, icon_chevron_left, icon_close, icon_reboot, tinted_svg};
use super::messages::{SystemFeedback, SystemMessage, SystemView};
use super::palette::Palette;
use super::state::SystemState;
use super::widgets::{flat_hover_button, icon_button, toggle_switch};
use crate::{ui, Message};
use daleph_system::BatteryStatus;
use iced::alignment::Vertical;
use iced::widget::{button, container, row, text};
use iced::{Border, Element, Length};

pub(super) fn header_bar<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    row![
        container(header_left(sys, p))
            .width(Length::Fill)
            .align_y(Vertical::Center),
        header_right(sys, p),
    ]
    .height(Length::Fixed(p.px(28.0)))
    .align_y(Vertical::Center)
    .into()
}

fn header_left<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    match sys.view {
        SystemView::Dashboard => match sys.battery {
            Some(bat) => battery_header_badge(bat, p),
            None => text("Control Center")
                .size(p.px(14.5))
                .font(ui::font_semibold())
                .color(p.fg)
                .into(),
        },
        SystemView::Bluetooth => back_header("Bluetooth", p),
        SystemView::Audio => back_header("Sound & Mixer", p),
        SystemView::Notifications => back_header("Notifications", p),
        SystemView::Wifi => back_header("Wi-Fi", p),
    }
}

fn battery_header_badge<'a>(bat: BatteryStatus, p: &Palette) -> Element<'a, Message> {
    let color = if bat.charging { p.accent } else { p.fg };
    let (surface, border, radius) = (p.surface, p.surface_border, p.px(14.0));
    container(
        row![
            tinted_svg(icon_battery(bat.charging), p.px(15.0), color),
            text(battery_label(bat))
                .size(p.px(12.0))
                .font(ui::font_semibold())
                .shaping(text::Shaping::Advanced)
                .color(color),
        ]
        .spacing(p.px(6.0))
        .align_y(Vertical::Center),
    )
    .padding([p.px(4.0), p.px(10.0)])
    .style(move |_theme| container::Style {
        background: Some(surface.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn battery_label(bat: BatteryStatus) -> String {
    if bat.charging {
        format!("{}% · Charging", bat.percent)
    } else if bat.full {
        format!("{}% · Full", bat.percent)
    } else {
        format!("{}%", bat.percent)
    }
}

fn header_right<'a>(sys: &SystemState, p: &Palette) -> Element<'a, Message> {
    let mut right = row![].spacing(p.px(6.0)).align_y(Vertical::Center);
    match sys.view {
        SystemView::Bluetooth if sys.bluetooth.available => {
            right = push_bt_controls(right, sys, p);
        }
        SystemView::Audio => {
            right = right.push(icon_button(
                tinted_svg(icon_reboot(), p.px(14.0), p.secondary),
                Some(Message::System(SystemMessage::RefreshAudio)),
                p,
            ));
        }
        SystemView::Notifications if sys.notifications.available => {
            right = push_notif_controls(right, sys.notifications.dnd, p);
        }
        _ => {}
    }
    right
        .push(icon_button(
            tinted_svg(icon_close(), p.px(14.0), p.secondary),
            Some(Message::System(SystemMessage::ClosePopup)),
            p,
        ))
        .into()
}

fn push_bt_controls<'a>(
    mut right: iced::widget::Row<'a, Message>,
    sys: &SystemState,
    p: &Palette,
) -> iced::widget::Row<'a, Message> {
    if sys.bluetooth.powered {
        let scan_color = if sys.bluetooth.discovering {
            p.accent
        } else {
            p.secondary
        };
        right = right.push(icon_button(
            tinted_svg(icon_reboot(), p.px(14.0), scan_color),
            Some(Message::System(SystemMessage::BtToggleDiscovery)),
            p,
        ));
    }
    right.push(toggle_switch(
        sys.bluetooth.powered,
        sys.busy.is_none(),
        Message::System(SystemMessage::BtTogglePower),
        p,
    ))
}

fn push_notif_controls<'a>(
    right: iced::widget::Row<'a, Message>,
    dnd: bool,
    p: &Palette,
) -> iced::widget::Row<'a, Message> {
    right
        .push(
            text("DND")
                .size(p.px(11.0))
                .font(ui::font_semibold())
                .color(if dnd { p.accent } else { p.muted_fg }),
        )
        .push(toggle_switch(
            dnd,
            true,
            Message::System(SystemMessage::ToggleDnd),
            p,
        ))
}

fn back_header<'a>(title: &str, p: &Palette) -> Element<'a, Message> {
    button(
        row![
            tinted_svg(icon_chevron_left(), p.px(15.0), p.accent),
            text(title.to_string())
                .size(p.px(14.0))
                .font(ui::font_semibold())
                .color(p.fg),
        ]
        .spacing(p.px(5.0))
        .align_y(Vertical::Center),
    )
    .padding([p.px(4.0), p.px(8.0)])
    .on_press(Message::System(SystemMessage::ShowDashboard))
    .style(flat_hover_button(p.accent, p.fg, p.radius, p.alpha))
    .into()
}

pub(super) fn feedback_banner<'a>(sys: &SystemState, p: &Palette) -> Option<Element<'a, Message>> {
    if let Some(busy) = &sys.busy {
        return Some(busy_banner(busy, p));
    }
    let (msg, fg, bg, border) = match sys.feedback.as_ref()? {
        SystemFeedback::Info(m) => (
            m,
            p.accent,
            ui::fade(p.accent, 0.14),
            ui::fade(p.accent, 0.38),
        ),
        SystemFeedback::Error(m) => (m, p.danger, p.danger_bg, ui::fade(p.danger, 0.45)),
    };
    let style = p.card_style(bg, border);
    Some(
        container(feedback_row(msg, fg, p))
            .width(Length::Fill)
            .padding([p.px(6.0), p.px(10.0)])
            .style(move |_theme| style)
            .into(),
    )
}

fn feedback_row<'a>(msg: &str, fg: iced::Color, p: &Palette) -> Element<'a, Message> {
    row![
        text(msg.to_string())
            .size(p.px(12.0))
            .font(ui::font_medium())
            .shaping(text::Shaping::Advanced)
            .color(fg)
            .width(Length::Fill),
        button(tinted_svg(icon_close(), p.px(12.0), fg))
            .padding([p.px(3.0), p.px(4.0)])
            .on_press(Message::System(SystemMessage::DismissFeedback))
            .style(flat_hover_button(fg, fg, 6.0, p.alpha)),
    ]
    .spacing(6)
    .align_y(Vertical::Center)
    .into()
}

fn busy_banner<'a>(busy: &str, p: &Palette) -> Element<'a, Message> {
    let style = p.card_style(ui::fade(p.accent, 0.14), ui::fade(p.accent, 0.40));
    container(
        text(busy.to_string())
            .size(p.px(12.0))
            .font(ui::font_medium())
            .shaping(text::Shaping::Advanced)
            .color(p.accent),
    )
    .width(Length::Fill)
    .padding([p.px(6.0), p.px(10.0)])
    .style(move |_theme| style)
    .into()
}
