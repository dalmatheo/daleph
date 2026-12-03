use super::clock::current_clock;
use super::messages::{Message, ShortcutAction};
use super::state::GreeterApp;
use daleph_greeter_core::{
    decode_background_rgba, run_power_action, switch_hyprland_layout, PowerAction,
};
use iced::keyboard::{self, key::Named, Key};
use iced::widget::{image, text_input};
use iced::{Subscription, Task};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(super) fn spawn_decode_bg(path: PathBuf) -> Task<Message> {
    Task::perform(
        async move {
            let path_copy = path.clone();
            let decoded =
                tokio::task::spawn_blocking(move || decode_background_rgba(&path_copy, 2560, 1440))
                    .await
                    .ok()
                    .flatten();
            (path, decoded)
        },
        |(path, data)| Message::BackgroundDecoded(path, data),
    )
}

impl GreeterApp {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => self.on_tick(),
            Message::UsernameChanged(v) => self.on_username_changed(v),
            Message::SelectUser(name) => self.on_select_user(name),
            Message::CycleUser(delta) => self.cycle_user(delta),
            Message::ToggleCustomUser => self.toggle_custom_user(),
            Message::PasswordChanged(v) => self.on_password_changed(v),
            Message::TogglePasswordVisible => self.toggle_pw_visible(),
            Message::CycleSession => self.cycle_session(),
            Message::CycleLayout => self.cycle_layout(),
            Message::CycleBackground => self.cycle_background(),
            Message::BackgroundDecoded(path, data) => self.on_bg_decoded(path, data),
            other => self.update_auth_or_power(other),
        }
    }

    fn update_auth_or_power(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Submit => self.handle_submit(),
            Message::AuthOutcome(res) => self.handle_auth_outcome(res),
            Message::RequestPower(action) => self.on_request_power(action),
            Message::ConfirmPower => self.on_confirm_power(),
            Message::CancelPower => self.on_cancel_power(),
            Message::FocusPassword => text_input::focus(self.ids.password.clone()),
            Message::ClearBanner => self.on_clear_banner(),
            Message::Shortcut(action) => self.on_shortcut(action),
            _ => Task::none(),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::Subscription::run(minute_stream),
            iced::keyboard::on_key_press(map_key_shortcut),
        ])
    }

    fn on_tick(&mut self) -> Task<Message> {
        self.clock = current_clock(self.config.clock_24h);
        Task::none()
    }

    fn on_username_changed(&mut self, val: String) -> Task<Message> {
        self.username_input = val;
        self.banner = None;
        Task::none()
    }

    fn on_select_user(&mut self, name: String) -> Task<Message> {
        self.username_input = name;
        self.custom_user_mode = false;
        self.banner = None;
        text_input::focus(self.ids.password.clone())
    }

    fn cycle_user(&mut self, delta: isize) -> Task<Message> {
        if self.users.is_empty() {
            return Task::none();
        }
        let len = self.users.len() as isize;
        self.user_idx = (self.user_idx as isize + delta).rem_euclid(len) as usize;
        self.username_input = self.users[self.user_idx].username.clone();
        self.custom_user_mode = false;
        self.banner = None;
        text_input::focus(self.ids.password.clone())
    }

    fn toggle_custom_user(&mut self) -> Task<Message> {
        self.custom_user_mode = !self.custom_user_mode;
        if self.custom_user_mode {
            return text_input::focus(self.ids.user.clone());
        }
        if let Some(user) = self.users.get(self.user_idx) {
            self.username_input = user.username.clone();
        }
        text_input::focus(self.ids.password.clone())
    }

    fn on_password_changed(&mut self, val: String) -> Task<Message> {
        self.password_input = val;
        if self.banner_is_error {
            self.banner = None;
        }
        Task::none()
    }

    fn toggle_pw_visible(&mut self) -> Task<Message> {
        self.password_visible = !self.password_visible;
        text_input::focus(self.ids.password.clone())
    }

    fn cycle_session(&mut self) -> Task<Message> {
        if self.sessions.len() > 1 {
            self.session_idx = (self.session_idx + 1) % self.sessions.len();
        }
        Task::none()
    }

    fn cycle_layout(&mut self) -> Task<Message> {
        if self.layouts.len() <= 1 {
            return Task::none();
        }
        self.layout_idx = (self.layout_idx + 1) % self.layouts.len();
        let idx = self.layout_idx;
        let _ = switch_hyprland_layout(idx);
        Task::none()
    }

    fn cycle_background(&mut self) -> Task<Message> {
        let Some(next) = self.bg_plan.cycle_next().cloned() else {
            return Task::none();
        };
        if self.bg_cache.contains_key(&next) {
            return Task::none();
        }
        spawn_decode_bg(next)
    }

    fn on_bg_decoded(&mut self, path: PathBuf, data: Option<(u32, u32, Vec<u8>)>) -> Task<Message> {
        if let Some((w, h, rgba)) = data {
            self.bg_cache
                .insert(path, image::Handle::from_rgba(w, h, rgba));
        }
        Task::none()
    }

    fn on_request_power(&mut self, action: PowerAction) -> Task<Message> {
        self.pending_power = Some(action);
        Task::none()
    }

    fn on_confirm_power(&mut self) -> Task<Message> {
        let Some(action) = self.pending_power.take() else {
            return Task::none();
        };
        if self.preview_mode {
            self.banner = Some(format!(
                "Preview: would run systemctl {}",
                action.systemctl_arg()
            ));
            self.banner_is_error = false;
            return Task::none();
        }
        if let Err(err) = run_power_action(action) {
            self.banner = Some(err);
            self.banner_is_error = true;
        }
        Task::none()
    }

    fn on_cancel_power(&mut self) -> Task<Message> {
        self.pending_power = None;
        Task::none()
    }

    fn on_clear_banner(&mut self) -> Task<Message> {
        self.banner = None;
        Task::none()
    }

    fn on_shortcut(&mut self, action: ShortcutAction) -> Task<Message> {
        match action {
            ShortcutAction::CycleLayout => self.cycle_layout(),
            ShortcutAction::CycleSession => self.cycle_session(),
            ShortcutAction::CycleBackground => self.cycle_background(),
            ShortcutAction::Escape => {
                self.pending_power = None;
                self.banner = None;
                Task::none()
            }
        }
    }
}

fn map_key_shortcut(key: Key, _mods: keyboard::Modifiers) -> Option<Message> {
    match key {
        Key::Named(Named::F2) => Some(Message::Shortcut(ShortcutAction::CycleLayout)),
        Key::Named(Named::F3) => Some(Message::Shortcut(ShortcutAction::CycleSession)),
        Key::Named(Named::F5) => Some(Message::Shortcut(ShortcutAction::CycleBackground)),
        Key::Named(Named::Escape) => Some(Message::Shortcut(ShortcutAction::Escape)),
        _ => None,
    }
}

fn minute_stream() -> impl futures::Stream<Item = Message> {
    futures::stream::unfold((), |()| async {
        tokio::time::sleep(until_next_minute()).await;
        Some((Message::Tick, ()))
    })
}

fn until_next_minute() -> Duration {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let into_min = since_epoch.as_millis() % 60_000;
    Duration::from_millis(60_000 - into_min as u64 + 25)
}
