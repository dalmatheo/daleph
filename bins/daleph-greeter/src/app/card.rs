use super::icons::{icon_chevron_left, icon_chevron_right, icon_eye, icon_lock, icon_user, tinted};
use super::messages::Message;
use super::state::GreeterApp;
use super::styles::{
    avatar_style, banner_style, card_style, font_medium, font_semibold, input_box_style,
    pill_style, primary_button_style, transparent_input_style, Palette,
};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, text, text_input};
use iced::{Element, Length};

impl GreeterApp {
    pub(super) fn login_card_view(&self) -> Element<'_, Message> {
        let p = self.palette;
        let mut inner = column![
            self.card_clock_header(p),
            self.user_field_view(p),
            self.password_field_view(p),
        ]
        .spacing(p.px(14.0))
        .align_x(Horizontal::Center)
        .width(Length::Fill);

        if let Some(msg) = &self.banner {
            inner = inner.push(banner_box(msg.as_str(), self.banner_is_error, p));
        }
        inner = inner.push(self.sign_in_button(p)).push(self.card_hints(p));

        container(inner)
            .width(Length::Fixed(p.px(390.0)))
            .padding(p.px(26.0))
            .style(move |_| card_style(p))
            .into()
    }

    fn card_clock_header(&self, p: Palette) -> Element<'_, Message> {
        let avatar = container(tinted(icon_user(), p.px(24.0), p.accent))
            .width(Length::Fixed(p.px(52.0)))
            .height(Length::Fixed(p.px(52.0)))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .style(move |_| avatar_style(p));

        column![
            text(self.clock.time.as_str())
                .size(p.px(42.0))
                .font(font_semibold())
                .color(p.fg),
            text(self.clock.date.as_str())
                .size(p.px(13.0))
                .font(font_medium())
                .color(p.secondary),
            avatar,
        ]
        .spacing(p.px(6.0))
        .align_x(Horizontal::Center)
        .into()
    }

    fn user_field_view(&self, p: Palette) -> Element<'_, Message> {
        if self.custom_user_mode || self.users.is_empty() {
            return self.custom_user_input(p);
        }
        let current = self.users.get(self.user_idx);
        let display = current
            .map(|u| u.display_name.as_str())
            .unwrap_or(self.username_input.as_str());
        let handle = current
            .filter(|u| u.display_name != u.username)
            .map(|u| format!("@{}", u.username));

        let mut row_ui = row![].spacing(p.px(8.0)).align_y(Vertical::Center);
        if self.users.len() > 1 {
            row_ui = row_ui.push(cycle_btn(icon_chevron_left(), Message::CycleUser(-1), p));
        }
        row_ui = row_ui
            .push(user_title_col(display, handle, p))
            .push(edit_user_button("Edit", p));
        if self.users.len() > 1 {
            row_ui = row_ui.push(cycle_btn(icon_chevron_right(), Message::CycleUser(1), p));
        }
        row_ui.width(Length::Fill).into()
    }

    fn custom_user_input(&self, p: Palette) -> Element<'_, Message> {
        let input = text_input("Username", &self.username_input)
            .id(self.ids.user.clone())
            .on_input(Message::UsernameChanged)
            .on_submit(Message::FocusPassword)
            .size(p.px(14.0))
            .padding([p.px(8.0), p.px(4.0)])
            .width(Length::Fill)
            .style(move |_, _| transparent_input_style(p));

        let mut r = row![tinted(icon_user(), p.px(16.0), p.secondary), input]
            .spacing(p.px(8.0))
            .align_y(Vertical::Center);
        if !self.users.is_empty() {
            r = r.push(edit_user_button("List", p));
        }
        container(r)
            .width(Length::Fill)
            .padding([0.0, p.px(10.0)])
            .style(move |_| input_box_style(p, false))
            .into()
    }

    fn password_prompt_and_secret(&self) -> (&str, bool) {
        match &self.auth_stage {
            super::auth::AuthStage::Prompting { message, secret } => {
                (message.as_str(), *secret && !self.password_visible)
            }
            _ => ("Password", !self.password_visible),
        }
    }

    fn password_field_view(&self, p: Palette) -> Element<'_, Message> {
        let (prompt, is_secret) = self.password_prompt_and_secret();
        let input = text_input(prompt, &self.password_input)
            .id(self.ids.password.clone())
            .secure(is_secret)
            .on_input(Message::PasswordChanged)
            .on_submit(Message::Submit)
            .size(p.px(14.0))
            .padding([p.px(9.0), p.px(4.0)])
            .width(Length::Fill)
            .style(move |_, _| transparent_input_style(p));

        let eye = eye_toggle_button(self.password_visible, p);

        container(
            row![tinted(icon_lock(), p.px(16.0), p.accent), input, eye]
                .spacing(p.px(8.0))
                .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .padding([0.0, p.px(10.0)])
        .style(move |_| input_box_style(p, true))
        .into()
    }

    fn sign_in_button(&self, p: Palette) -> Element<'_, Message> {
        let busy = self.auth_stage.is_busy();
        let label = match &self.auth_stage {
            super::auth::AuthStage::Authenticating => "Authenticating...",
            super::auth::AuthStage::Starting => "Starting session...",
            _ => "Sign In",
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
        .style(move |_, status| primary_button_style(p, busy, status));

        if busy {
            btn.into()
        } else {
            btn.on_press(Message::Submit).into()
        }
    }

    fn card_hints(&self, p: Palette) -> Element<'_, Message> {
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

fn user_title_col<'a>(
    display: &'a str,
    handle: Option<String>,
    p: Palette,
) -> Element<'a, Message> {
    let mut col = column![text(display)
        .size(p.px(16.0))
        .font(font_semibold())
        .color(p.fg)]
    .spacing(p.px(1.0))
    .align_x(Horizontal::Center)
    .width(Length::Fill);
    if let Some(h) = handle {
        col = col.push(text(h).size(p.px(11.5)).color(p.muted_fg));
    }
    col.into()
}

fn cycle_btn<'a>(
    handle: iced::widget::svg::Handle,
    msg: Message,
    p: Palette,
) -> Element<'a, Message> {
    button(tinted(handle, p.px(14.0), p.secondary))
        .padding(p.px(6.0))
        .on_press(msg)
        .style(move |_, status| pill_style(p, false, status))
        .into()
}

fn edit_user_button<'a>(label: &'a str, p: Palette) -> Element<'a, Message> {
    button(
        text(label)
            .size(p.px(11.0))
            .font(font_medium())
            .color(p.secondary),
    )
    .padding([p.px(4.0), p.px(9.0)])
    .on_press(Message::ToggleCustomUser)
    .style(move |_, status| pill_style(p, false, status))
    .into()
}

fn eye_toggle_button<'a>(visible: bool, p: Palette) -> Element<'a, Message> {
    button(tinted(icon_eye(visible), p.px(15.0), p.muted_fg))
        .padding(p.px(4.0))
        .on_press(Message::TogglePasswordVisible)
        .style(move |_, status| pill_style(p, false, status))
        .into()
}

fn banner_box<'a>(msg: &'a str, is_error: bool, p: Palette) -> Element<'a, Message> {
    let color = if is_error { p.danger } else { p.accent };
    container(text(msg).size(p.px(12.0)).color(color))
        .width(Length::Fill)
        .padding([p.px(8.0), p.px(10.0)])
        .style(move |_| banner_style(p, is_error))
        .into()
}
