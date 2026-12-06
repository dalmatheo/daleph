use super::icons::{
    icon_image, icon_keyboard, icon_layers, icon_power, icon_reboot, icon_suspend, tinted,
};
use super::messages::Message;
use super::state::GreeterApp;
use super::styles::{danger_button_style, font_medium, font_semibold, pill_style, Palette};
use daleph_greeter_core::PowerAction;
use iced::alignment::Vertical;
use iced::widget::{button, row, text, Space};
use iced::{Element, Length};

impl GreeterApp {
    pub(super) fn topbar_view(&self) -> Element<'_, Message> {
        let p = self.palette;
        row![
            self.left_bar_pills(p),
            Space::with_width(Length::Fill),
            self.right_bar_controls(p),
        ]
        .width(Length::Fill)
        .align_y(Vertical::Center)
        .padding([p.px(18.0), p.px(24.0)])
        .into()
    }

    fn left_bar_pills(&self, p: Palette) -> Element<'_, Message> {
        let mut r = row![
            text(self.hostname.as_str())
                .size(p.px(12.5))
                .font(font_semibold())
                .color(p.secondary),
            self.session_pill(p),
        ]
        .spacing(p.px(10.0))
        .align_y(Vertical::Center);
        if self.bg_plan.has_multiple() {
            r = r.push(self.background_pill(p));
        }
        r.into()
    }

    fn session_pill(&self, p: Palette) -> Element<'_, Message> {
        let label = self
            .sessions
            .get(self.session_idx)
            .map(|s| format!("{} · {}", s.name, s.session_type.label()))
            .unwrap_or_else(|| "No session".to_string());
        let content = row![
            tinted(icon_layers(), p.px(14.0), p.accent),
            text(label).size(p.px(12.0)).font(font_medium()).color(p.fg),
        ]
        .spacing(p.px(7.0))
        .align_y(Vertical::Center);

        button(content)
            .padding([p.px(6.0), p.px(12.0)])
            .on_press(Message::CycleSession)
            .style(move |_, status| pill_style(p, false, status))
            .into()
    }

    fn background_pill(&self, p: Palette) -> Element<'_, Message> {
        let idx = self.bg_plan.current + 1;
        let total = self.bg_plan.paths.len();
        let content = row![
            tinted(icon_image(), p.px(13.0), p.secondary),
            text(format!("{idx}/{total}"))
                .size(p.px(11.5))
                .font(font_medium())
                .color(p.secondary),
        ]
        .spacing(p.px(6.0))
        .align_y(Vertical::Center);

        button(content)
            .padding([p.px(6.0), p.px(10.0)])
            .on_press(Message::CycleBackground)
            .style(move |_, status| pill_style(p, false, status))
            .into()
    }

    fn right_bar_controls(&self, p: Palette) -> Element<'_, Message> {
        let mut r = row![].spacing(p.px(8.0)).align_y(Vertical::Center);
        if self.locks.caps_lock {
            r = r.push(lock_badge("CAPS", p));
        }
        if self.locks.num_lock {
            r = r.push(lock_badge("NUM", p));
        }
        r = r.push(self.layout_pill(p));
        if self.config.show_power_actions {
            if let Some(pending) = self.pending_power {
                r = r.push(power_confirm_row(pending, p));
            } else {
                r = r
                    .push(power_icon_btn(icon_suspend(), PowerAction::Suspend, p))
                    .push(power_icon_btn(icon_reboot(), PowerAction::Reboot, p))
                    .push(power_icon_btn(icon_power(), PowerAction::PowerOff, p));
            }
        }
        r.into()
    }

    fn layout_pill(&self, p: Palette) -> Element<'_, Message> {
        let label = self
            .layouts
            .get(self.layout_idx)
            .map(|l| l.label.as_str())
            .unwrap_or("US");
        let active = self.layouts.len() > 1;
        let content = row![
            tinted(icon_keyboard(), p.px(14.0), p.accent),
            text(label)
                .size(p.px(12.0))
                .font(font_semibold())
                .color(p.fg),
        ]
        .spacing(p.px(7.0))
        .align_y(Vertical::Center);

        let btn = button(content)
            .padding([p.px(6.0), p.px(12.0)])
            .style(move |_, status| pill_style(p, active, status));
        if active {
            btn.on_press(Message::CycleLayout).into()
        } else {
            btn.into()
        }
    }
}

fn power_icon_btn<'a>(
    handle: iced::widget::svg::Handle,
    action: PowerAction,
    p: Palette,
) -> Element<'a, Message> {
    button(tinted(handle, p.px(15.0), p.secondary))
        .padding([p.px(7.0), p.px(9.0)])
        .on_press(Message::RequestPower(action))
        .style(move |_, status| pill_style(p, false, status))
        .into()
}

fn power_confirm_row<'a>(action: PowerAction, p: Palette) -> Element<'a, Message> {
    let confirm = button(
        text(format!("{}?", action.label()))
            .size(p.px(12.0))
            .font(font_semibold())
            .color(p.danger),
    )
    .padding([p.px(6.0), p.px(12.0)])
    .on_press(Message::ConfirmPower)
    .style(move |_, status| danger_button_style(p, status));

    let cancel = button(
        text("Cancel")
            .size(p.px(11.5))
            .font(font_medium())
            .color(p.secondary),
    )
    .padding([p.px(6.0), p.px(10.0)])
    .on_press(Message::CancelPower)
    .style(move |_, status| pill_style(p, false, status));

    row![confirm, cancel]
        .spacing(p.px(6.0))
        .align_y(Vertical::Center)
        .into()
}

fn lock_badge<'a>(label: &'a str, p: Palette) -> Element<'a, Message> {
    iced::widget::container(
        text(label)
            .size(p.px(10.5))
            .font(font_semibold())
            .color(p.accent),
    )
    .padding([p.px(4.0), p.px(9.0)])
    .style(move |_| super::styles::banner_style(p, false))
    .into()
}
