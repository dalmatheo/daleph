use super::clock::current_clock;
use super::messages::{Message, ShortcutAction};
use super::state::GreeterApp;
use super::streams::{spawn_decode_bg, spawn_lock_poll};
use daleph_greeter_core::{run_power_action, switch_hyprland_layout, LockIndicators, PowerAction};
use iced::widget::{image, text_input};
use iced::Task;
use std::path::PathBuf;
use std::time::Instant;

impl GreeterApp {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => self.on_tick(),
            Message::LockoutTick => self.on_lockout_tick(),
            Message::SyncLocks => self.on_sync_locks(),
            Message::LockIndicatorsSynced(locks) => self.on_locks_synced(locks),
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
            Message::StartFingerprintAuth => self.start_fingerprint_auth(),
            Message::CancelAuth => self.cancel_auth(),
            Message::AuthEvent(gen, ev) => self.handle_auth_event(gen, ev),
            Message::RequestPower(action) => self.on_request_power(action),
            Message::ConfirmPower => self.on_confirm_power(),
            Message::CancelPower => self.on_cancel_power(),
            Message::FocusPassword => text_input::focus(self.ids.password.clone()),
            Message::ClearBanner => self.on_clear_banner(),
            Message::Shortcut(action) => self.on_shortcut(action),
            _ => Task::none(),
        }
    }

    fn on_tick(&mut self) -> Task<Message> {
        self.clock = current_clock(self.config.clock_24h);
        Task::none()
    }

    fn on_lockout_tick(&mut self) -> Task<Message> {
        let Some(until) = self.lockout_until else {
            return Task::none();
        };
        let now = Instant::now();
        if now < until {
            let ms = until.saturating_duration_since(now).as_millis();
            self.lockout_remaining = ms.div_ceil(1000) as u64;
            return Task::none();
        }
        self.lockout_until = None;
        self.lockout_remaining = 0;
        if let Some(b) = &mut self.banner {
            if let Some((head, _)) = b.rsplit_once(", wait ") {
                *b = format!("{head})");
            }
        }
        text_input::focus(self.ids.password.clone())
    }

    fn on_sync_locks(&mut self) -> Task<Message> {
        if let Some((caps_lock, num_lock)) = iced_layershell::keyboard_lock_state() {
            self.locks = LockIndicators {
                caps_lock,
                num_lock,
            };
            return Task::none();
        }
        spawn_lock_poll()
    }

    fn on_locks_synced(&mut self, locks: LockIndicators) -> Task<Message> {
        self.locks = locks;
        Task::none()
    }

    fn on_username_changed(&mut self, val: String) -> Task<Message> {
        if self.username_input.trim() != val.trim() {
            self.reset_auth_failures();
            self.sync_session_for_user(&val);
        }
        self.username_input = val;
        self.banner = None;
        self.banner_is_error = false;
        Task::none()
    }

    fn on_select_user(&mut self, name: String) -> Task<Message> {
        self.switch_active_user(name, false);
        text_input::focus(self.ids.password.clone())
    }

    fn cycle_user(&mut self, delta: isize) -> Task<Message> {
        if self.users.is_empty() {
            return Task::none();
        }
        let len = self.users.len() as isize;
        self.user_idx = (self.user_idx as isize + delta).rem_euclid(len) as usize;
        let name = self.users[self.user_idx].username.clone();
        self.switch_active_user(name, false);
        text_input::focus(self.ids.password.clone())
    }

    fn toggle_custom_user(&mut self) -> Task<Message> {
        self.custom_user_mode = !self.custom_user_mode;
        if self.custom_user_mode {
            return text_input::focus(self.ids.user.clone());
        }
        if let Some(user) = self.users.get(self.user_idx) {
            let name = user.username.clone();
            self.switch_active_user(name, false);
        }
        text_input::focus(self.ids.password.clone())
    }

    fn switch_active_user(&mut self, name: String, custom_mode: bool) {
        self.abort_pending_auth();
        self.auth_stage = super::auth::AuthStage::Idle;
        self.username_input = name.clone();
        self.custom_user_mode = custom_mode;
        self.password_input.clear();
        self.banner = None;
        self.banner_is_error = false;
        self.reset_auth_failures();
        self.sync_session_for_user(&name);
    }

    fn on_password_changed(&mut self, val: String) -> Task<Message> {
        self.password_input.replace(val);
        if self.banner_is_error && !self.is_locked_out() {
            self.banner = None;
            self.banner_is_error = false;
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
            ShortcutAction::Fingerprint => self.start_fingerprint_auth(),
            ShortcutAction::Escape => {
                if self.auth_stage.is_busy() {
                    return self.cancel_auth();
                }
                self.pending_power = None;
                if !self.is_locked_out() {
                    self.banner = None;
                    self.banner_is_error = false;
                }
                Task::none()
            }
        }
    }
}
