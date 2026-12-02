use super::auth::{AuthStage, GreetdHandle};
use super::clock::{current_clock, read_hostname, ClockDisplay};
use super::handlers::spawn_decode_bg;
use super::messages::Message;
use super::styles::Palette;
use daleph_greeter_core::config::{resolve_theme_path, GreeterConfig};
use daleph_greeter_core::{
    apply_layouts_to_hyprland, build_layout_list, detect_system_layout, load_human_users,
    scan_sessions, BackgroundPlan, GreeterState, KeyboardLayout, PowerAction, SessionEntry,
    UserEntry,
};
use daleph_theme::ThemeConfig;
use iced::widget::{image, text_input};
use iced::Task;
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;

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
    pub(super) users: Vec<UserEntry>,
    pub(super) user_idx: usize,
    pub(super) custom_user_mode: bool,
    pub(super) username_input: String,
    pub(super) password_input: String,
    pub(super) password_visible: bool,
    pub(super) sessions: Vec<SessionEntry>,
    pub(super) session_idx: usize,
    pub(super) layouts: Vec<KeyboardLayout>,
    pub(super) layout_idx: usize,
    pub(super) bg_plan: BackgroundPlan,
    pub(super) bg_cache: HashMap<PathBuf, image::Handle>,
    pub(super) auth_stage: AuthStage,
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

struct BootState {
    palette: Palette,
    config: GreeterConfig,
    state_path: PathBuf,
    users: Vec<UserEntry>,
    user_idx: usize,
    custom_user_mode: bool,
    username_input: String,
    sessions: Vec<SessionEntry>,
    session_idx: usize,
    layouts: Vec<KeyboardLayout>,
    bg_plan: BackgroundPlan,
}

impl GreeterApp {
    pub fn boot(args: BootArgs) -> (Self, Task<Message>) {
        let app = Self::init_state(args);
        apply_layouts_to_hyprland(&app.layouts);
        let task = app.startup_tasks();
        (app, task)
    }

    pub(super) fn init_state(args: BootArgs) -> Self {
        let cfg = GreeterConfig::load(args.config_path.as_deref());
        let palette = Palette::from_theme(&load_resolved_theme(args.theme_path.as_deref(), &cfg));
        let state_path = GreeterState::resolve_path(cfg.state_file.as_deref());
        let saved = GreeterState::load(&state_path);
        let users = load_human_users();
        let sessions = scan_sessions(&cfg.sessions_dirs);
        let (user_idx, username_input, custom_user_mode) =
            pick_initial_user(&args, &cfg, &saved, &users);
        let session_idx = pick_initial_session(&cfg, &saved, &sessions);
        let layouts = build_layout_list(&cfg.keyboard_layouts, detect_system_layout());
        let bg_plan =
            BackgroundPlan::discover(args.background_path.as_deref(), cfg.background.as_deref());
        let boot = BootState {
            palette,
            config: cfg,
            state_path,
            users,
            user_idx,
            custom_user_mode,
            username_input,
            sessions,
            session_idx,
            layouts,
            bg_plan,
        };
        Self::from_boot(boot, args.preview)
    }

    fn from_boot(boot: BootState, preview_mode: bool) -> Self {
        let clock = current_clock(boot.config.clock_24h);
        Self {
            palette: boot.palette,
            config: boot.config,
            state_path: boot.state_path,
            users: boot.users,
            user_idx: boot.user_idx,
            custom_user_mode: boot.custom_user_mode,
            username_input: boot.username_input,
            sessions: boot.sessions,
            session_idx: boot.session_idx,
            layouts: boot.layouts,
            bg_plan: boot.bg_plan,
            hostname: read_hostname(),
            clock,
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
}

fn load_resolved_theme(cli_theme: Option<&std::path::Path>, cfg: &GreeterConfig) -> ThemeConfig {
    match resolve_theme_path(cli_theme, cfg) {
        Some(path) => ThemeConfig::load_from(path),
        None => ThemeConfig::load(),
    }
}

fn pick_initial_user(
    args: &BootArgs,
    cfg: &GreeterConfig,
    saved: &GreeterState,
    users: &[UserEntry],
) -> (usize, String, bool) {
    let preferred = args
        .initial_user
        .as_deref()
        .or(cfg.default_user.as_deref())
        .or(saved.last_user.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(name) = preferred {
        if let Some(idx) = users.iter().position(|u| u.username == name) {
            return (idx, name.to_string(), false);
        }
        return (0, name.to_string(), true);
    }
    if let Some(first) = users.first() {
        return (0, first.username.clone(), false);
    }
    (0, String::new(), true)
}

fn pick_initial_session(
    cfg: &GreeterConfig,
    saved: &GreeterState,
    sessions: &[SessionEntry],
) -> usize {
    let preferred = cfg
        .default_session
        .as_deref()
        .or(saved.last_session.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let Some(name) = preferred else {
        return 0;
    };
    sessions
        .iter()
        .position(|s| s.id.eq_ignore_ascii_case(name) || s.name.eq_ignore_ascii_case(name))
        .unwrap_or(0)
}
