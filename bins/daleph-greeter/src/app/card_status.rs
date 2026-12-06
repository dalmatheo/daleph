use super::auth::AuthStage;
use super::messages::Message;
use super::state::GreeterApp;
use super::styles::{banner_style, font_semibold, primary_button_style, Palette};
use iced::alignment::Horizontal;
use iced::widget::{button, container, text};
use iced::{Element, Length};

impl GreeterApp {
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

    pub(super) fn card_hints(&self, p: Palette) -> Element<'_, Message> {
        let mut hints = String::from("Enter Sign In  ·  F2 Layout  ·  F3 Session");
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

pub(super) fn banner_box<'a>(msg: &'a str, is_error: bool, p: Palette) -> Element<'a, Message> {
    let color = if is_error { p.danger } else { p.accent };
    container(text(msg).size(p.px(12.0)).color(color))
        .width(Length::Fill)
        .padding([p.px(8.0), p.px(10.0)])
        .style(move |_| banner_style(p, is_error))
        .into()
}
