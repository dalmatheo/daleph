use super::auth::AuthStage;
use super::icons::{icon_fingerprint, tinted};
use super::messages::Message;
use super::state::GreeterApp;
use super::styles::{
    banner_style, font_medium, font_semibold, pill_style, primary_button_style, Palette,
};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, container, row, text};
use iced::{Element, Length};

impl GreeterApp {
    pub(super) fn push_card_footer<'a>(
        &'a self,
        mut col: iced::widget::Column<'a, Message>,
        p: Palette,
    ) -> iced::widget::Column<'a, Message> {
        if self.locks.caps_lock {
            col = col.push(caps_lock_notice(p));
        }
        if let Some(msg) = &self.banner {
            col = col.push(banner_box(
                msg.as_str(),
                self.banner_is_error,
                self.auth_stage.is_busy(),
                p,
            ));
        }
        col.push(self.action_buttons_row(p))
            .push(self.card_hints(p))
    }

    pub(super) fn action_buttons_row(&self, p: Palette) -> Element<'_, Message> {
        if !self.fingerprint_enabled {
            return self.sign_in_button(p);
        }
        row![self.sign_in_button(p), self.fingerprint_button(p)]
            .spacing(p.px(8.0))
            .align_y(Vertical::Center)
            .width(Length::Fill)
            .into()
    }

    pub(super) fn sign_in_button(&self, p: Palette) -> Element<'_, Message> {
        let disabled = self.auth_stage.is_busy() || self.is_locked_out();
        let label = match &self.auth_stage {
            AuthStage::Authenticating => "Authenticating...".to_string(),
            AuthStage::Starting => "Starting session...".to_string(),
            _ if self.is_locked_out() => format!("Wait {}s...", self.lockout_remaining),
            _ => "Sign In".to_string(),
        };
        let btn = button(
            text(label)
                .size(p.px(14.0))
                .font(font_semibold())
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        )
        .width(Length::Fill)
        .padding([p.px(10.0), p.px(14.0)])
        .style(move |_, status| primary_button_style(p, disabled, status));
        if disabled {
            btn.into()
        } else {
            btn.on_press(Message::Submit).into()
        }
    }

    fn fingerprint_button(&self, p: Palette) -> Element<'_, Message> {
        let active = self.auth_stage.is_busy() && !self.is_locked_out();
        let disabled = self.auth_stage.is_busy() || self.is_locked_out();
        let color = if disabled { p.muted_fg } else { p.accent };
        let btn = button(tinted(icon_fingerprint(), p.px(18.0), color))
            .padding([p.px(10.0), p.px(12.0)])
            .style(move |_, status| pill_style(p, active, status));
        if disabled {
            btn.into()
        } else {
            btn.on_press(Message::StartFingerprintAuth).into()
        }
    }

    pub(super) fn card_hints(&self, p: Palette) -> Element<'_, Message> {
        let mut hints = String::from("Enter Sign In  ·  F2 Layout  ·  F3 Session");
        if self.fingerprint_enabled {
            hints.push_str("  ·  F4 Finger");
        }
        if self.bg_plan.has_multiple() {
            hints.push_str("  ·  F5 Wallpaper");
        }
        text(hints)
            .size(p.px(10.5))
            .color(p.muted_fg)
            .align_x(Horizontal::Center)
            .into()
    }
}

pub(super) fn caps_lock_notice<'a>(p: Palette) -> Element<'a, Message> {
    text("Caps Lock is on")
        .size(p.px(11.5))
        .font(font_medium())
        .color(p.accent)
        .width(Length::Fill)
        .into()
}

pub(super) fn banner_box<'a>(
    msg: &'a str,
    is_error: bool,
    cancellable: bool,
    p: Palette,
) -> Element<'a, Message> {
    let color = if is_error { p.danger } else { p.accent };
    let mut r = row![text(msg).size(p.px(12.0)).color(color).width(Length::Fill)]
        .spacing(p.px(8.0))
        .align_y(Vertical::Center);
    if cancellable && !is_error {
        let cancel = button(
            text("Cancel")
                .size(p.px(11.0))
                .font(font_medium())
                .color(p.secondary),
        )
        .padding([p.px(3.0), p.px(8.0)])
        .on_press(Message::CancelAuth)
        .style(move |_, status| pill_style(p, false, status));
        r = r.push(cancel);
    }
    container(r)
        .width(Length::Fill)
        .padding([p.px(8.0), p.px(10.0)])
        .style(move |_| banner_style(p, is_error))
        .into()
}
