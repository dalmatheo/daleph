use super::icons::{icon_lock, icon_logout, icon_power, icon_reboot, icon_sleep, tinted_svg};
use super::messages::SystemMessage;
use super::palette::Palette;
use super::widgets::{danger_button, flat_hover_button, secondary_button};
use crate::{ui, Message};
use daleph_system::PowerAction;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, svg, text};
use iced::{Element, Length};

pub(super) fn power_confirm_bar<'a>(action: PowerAction, p: &Palette) -> Element<'a, Message> {
    let style = p.card_style(p.danger_bg, ui::fade(p.danger, 0.45));
    container(
        row![
            text(action.confirm_prompt())
                .size(p.px(12.0))
                .font(ui::font_semibold())
                .color(p.fg)
                .width(Length::Fill),
            confirm_buttons(action, p),
        ]
        .spacing(p.px(6.0))
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(p.px(56.0)))
    .padding([0.0, p.px(12.0)])
    .align_y(Vertical::Center)
    .style(move |_theme| style)
    .into()
}

fn confirm_buttons<'a>(action: PowerAction, p: &Palette) -> Element<'a, Message> {
    row![
        secondary_button(
            "Cancel",
            Some(Message::System(SystemMessage::CancelPower)),
            p,
        ),
        danger_button(
            action.label(),
            Some(Message::System(SystemMessage::ConfirmPower(action))),
            p,
        ),
    ]
    .spacing(p.px(6.0))
    .align_y(Vertical::Center)
    .into()
}

pub(super) fn power_bar<'a>(p: &Palette) -> Element<'a, Message> {
    let actions = [
        (PowerAction::Lock, icon_lock(), false),
        (PowerAction::Suspend, icon_sleep(), false),
        (PowerAction::Logout, icon_logout(), false),
        (PowerAction::Reboot, icon_reboot(), false),
        (PowerAction::Shutdown, icon_power(), true),
    ];

    let mut bar = row![]
        .width(Length::Fill)
        .height(Length::Fill)
        .spacing(p.px(4.0))
        .align_y(Vertical::Center);
    for (action, icon, is_danger) in actions {
        bar = bar.push(power_action_button(action, icon, is_danger, p));
    }

    let style = p.card_style(p.surface, p.surface_border);
    container(bar)
        .width(Length::Fill)
        .height(Length::Fixed(p.px(56.0)))
        .padding([p.px(4.0), p.px(4.0)])
        .style(move |_theme| style)
        .into()
}

fn power_action_button<'a>(
    action: PowerAction,
    icon: svg::Handle,
    is_danger: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let icon_color = if is_danger { p.danger } else { p.fg };
    let hover_tint = if is_danger { p.danger } else { p.accent };

    button(power_button_content(action, icon, is_danger, p))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([p.px(7.0), p.px(2.0)])
        .on_press(Message::System(SystemMessage::RequestPower(action)))
        .style(flat_hover_button(
            hover_tint,
            icon_color,
            p.radius * 0.8,
            p.alpha,
        ))
        .into()
}

fn power_button_content<'a>(
    action: PowerAction,
    icon: svg::Handle,
    is_danger: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let icon_color = if is_danger { p.danger } else { p.fg };
    let label_color = if is_danger { p.danger } else { p.secondary };
    column![
        container(tinted_svg(icon, p.px(15.0), icon_color))
            .width(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
        text(action.label())
            .size(p.px(10.0))
            .font(ui::font_medium())
            .wrapping(text::Wrapping::None)
            .width(Length::Fill)
            .align_x(Horizontal::Center)
            .color(label_color),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .spacing(p.px(4.0))
    .align_x(Horizontal::Center)
    .into()
}
