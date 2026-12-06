use super::auth::{AuthStage, GreetdHandle};
use super::boot::{find_session_index, load_boot_state, BootState};
use super::clock::{read_hostname, ClockDisplay};
use super::messages::Message;
use super::streams::spawn_decode_bg;
use super::styles::Palette;
use daleph_greeter_core::config::GreeterConfig;
use daleph_greeter_core::{
    apply_layouts_to_hyprland, BackgroundPlan, GreeterState, KeyboardLayout, LockIndicators,
    PowerAction, SecretString, SessionEntry, UserEntry,
};
use iced::widget::{image, text_input};
use iced::Task;
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct BootArgs {
    pub config_path: Option<PathBuf>,
    pub theme_path: Option<PathBuf>,
    pub background_path: Option<PathBuf>,
    pub initial_user: Option<String>,
    pub preview: bool,
}

pub(super) struct InputIds {
    pub password: text_input::Id,
    pub user: text_input::Id,
}

impl Default for InputIds {
    fn default() -> Self {
        Self {
            password: text_input::Id::unique(),
            user: text_input::Id::unique(),
        }
    }
}

#[derive(Default)]
pub struct GreeterApp {
    pub(super) palette: Palette,
    pub(super) config: GreeterConfig,
    pub(super) state_path: PathBuf,
    pub(super) saved_state: GreeterState,
    pub(super) users: Vec<UserEntry>,
    pub(super) user_idx: usize,
    pub(super) custom_user_mode: bool,
    pub(super) username_input: String,
    pub(super) password_input: SecretString,
    pub(super) password_visible: bool,
    pub(super) sessions: Vec<SessionEntry>,
    pub(super) session_idx: usize,
    pub(super) layouts: Vec<KeyboardLayout>,
    pub(super) layout_idx: usize,
    pub(super) bg_plan: BackgroundPlan,
    pub(super) bg_cache: HashMap<PathBuf, image::Handle>,
    pub(super) locks: LockIndicators,
    pub(super) fingerprint_enabled: bool,
    pub(super) auth_stage: AuthStage,
    pub(super) auth_gen: u64,
    pub(super) auth_abort: Option<iced::task::Handle>,
    pub(super) failed_attempts: u32,
    pub(super) lockout_until: Option<Instant>,
    pub(super) lockout_remaining: u64,
    pub(super) banner: Option<String>,
    pub(super) banner_is_error: bool,
    pub(super) pending_power: Option<PowerAction>,
    pub(super) hostname: String,
    pub(super) clock: ClockDisplay,
    pub(super) ids: InputIds,
    pub(super) primary_window: Cell<Option<iced::window::Id>>,
    pub(super) preview_mode: bool,
    pub(super) client: GreetdHandle,
}

impl GreeterApp {
    pub fn boot(args: BootArgs) -> (Self, Task<Message>) {
        let app = Self::init_state(args);
        apply_layouts_to_hyprland(&app.layouts);
        let task = app.startup_tasks();
        (app, task)
    }

    pub(super) fn init_state(args: BootArgs) -> Self {
        let boot = load_boot_state(&args);
        Self::from_boot(boot, args.preview)
    }

    fn from_boot(boot: BootState, preview_mode: bool) -> Self {
        Self {
            palette: boot.palette,
            config: boot.config,
            state_path: boot.state_path,
            saved_state: boot.saved_state,
            users: boot.users,
            user_idx: boot.user_idx,
            custom_user_mode: boot.custom_user_mode,
            username_input: boot.username_input,
            sessions: boot.sessions,
            session_idx: boot.session_idx,
            layouts: boot.layouts,
            bg_plan: boot.bg_plan,
            locks: boot.locks,
            fingerprint_enabled: boot.fingerprint_enabled,
            hostname: read_hostname(),
            clock: boot.clock,
            preview_mode,
            ..Default::default()
        }
    }

    fn startup_tasks(&self) -> Task<Message> {
        let focus_id = if self.username_input.is_empty() {
            self.ids.user.clone()
        } else {
            self.ids.password.clone()
        };
        let focus = text_input::focus(focus_id);
        match self.bg_plan.current_path() {
            Some(path) => Task::batch([focus, spawn_decode_bg(path.clone())]),
            None => focus,
        }
    }

    pub fn namespace(&self) -> String {
        "daleph-greeter".to_string()
    }

    pub fn style(&self, _theme: &iced::Theme) -> iced_layershell::Appearance {
        iced_layershell::Appearance {
            background_color: self.palette.backdrop,
            text_color: self.palette.fg,
        }
    }

    pub fn remove_id(&mut self, id: iced::window::Id) {
        if self.primary_window.get() == Some(id) {
            self.primary_window.set(None);
        }
    }

    pub(super) fn sync_session_for_user(&mut self, username: &str) {
        let trimmed = username.trim();
        let target = self
            .saved_state
            .user_sessions
            .get(trimmed)
            .map(String::as_str)
            .or(self.config.default_session.as_deref());
        if let Some(name) = target {
            if let Some(idx) = find_session_index(&self.sessions, name) {
                self.session_idx = idx;
            }
        }
    }

    pub(super) fn is_locked_out(&self) -> bool {
        self.lockout_until
            .is_some_and(|until| Instant::now() < until)
    }

    pub(super) fn reset_auth_failures(&mut self) {
        self.failed_attempts = 0;
        self.lockout_until = None;
        self.lockout_remaining = 0;
    }
}
