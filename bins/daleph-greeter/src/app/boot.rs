use super::clock::{current_clock, ClockDisplay};
use super::state::BootArgs;
use super::styles::Palette;
use daleph_greeter_core::config::{resolve_theme_path, GreeterConfig};
use daleph_greeter_core::{
    build_layout_list, detect_fingerprint_pam, detect_system_layout, load_human_users,
    read_lock_indicators, scan_sessions, BackgroundPlan, GreeterState, KeyboardLayout,
    LockIndicators, SessionEntry, UserEntry,
};
use daleph_theme::ThemeConfig;
use std::path::{Path, PathBuf};

pub(super) struct BootState {
    pub palette: Palette,
    pub config: GreeterConfig,
    pub state_path: PathBuf,
    pub saved_state: GreeterState,
    pub users: Vec<UserEntry>,
    pub user_idx: usize,
    pub custom_user_mode: bool,
    pub username_input: String,
    pub sessions: Vec<SessionEntry>,
    pub session_idx: usize,
    pub layouts: Vec<KeyboardLayout>,
    pub bg_plan: BackgroundPlan,
    pub locks: LockIndicators,
    pub fingerprint_enabled: bool,
    pub clock: ClockDisplay,
}

pub(super) fn load_boot_state(args: &BootArgs) -> BootState {
    let config = GreeterConfig::load(args.config_path.as_deref());
    let state_path = GreeterState::resolve_path(config.state_file.as_deref());
    let saved_state = GreeterState::load(&state_path);
    let users = load_human_users();
    let sessions = scan_sessions(&config.sessions_dirs);
    let (user_idx, username_input, custom_user_mode) =
        pick_initial_user(args, &config, &saved_state, &users);
    let session_idx = pick_initial_session(&config, &saved_state, &username_input, &sessions);
    let (bg_plan, fingerprint_enabled) = resolve_bg_and_fp(args, &config);
    let clock = current_clock(config.clock_24h);
    BootState {
        palette: Palette::from_theme(&load_resolved_theme(args.theme_path.as_deref(), &config)),
        layouts: build_layout_list(&config.keyboard_layouts, detect_system_layout()),
        config,
        state_path,
        saved_state,
        users,
        user_idx,
        custom_user_mode,
        username_input,
        sessions,
        session_idx,
        bg_plan,
        locks: read_lock_indicators(),
        fingerprint_enabled,
        clock,
    }
}

fn resolve_bg_and_fp(args: &BootArgs, cfg: &GreeterConfig) -> (BackgroundPlan, bool) {
    let bg = BackgroundPlan::discover(args.background_path.as_deref(), cfg.background.as_deref());
    let fp = cfg
        .enable_fingerprint
        .unwrap_or_else(detect_fingerprint_pam)
        || args.preview;
    (bg, fp)
}

pub(super) fn load_resolved_theme(cli_theme: Option<&Path>, cfg: &GreeterConfig) -> ThemeConfig {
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

pub(super) fn pick_initial_session(
    cfg: &GreeterConfig,
    saved: &GreeterState,
    username: &str,
    sessions: &[SessionEntry],
) -> usize {
    let trimmed = username.trim();
    let per_user = if trimmed.is_empty() {
        None
    } else {
        saved.user_sessions.get(trimmed).map(String::as_str)
    };
    let preferred = per_user
        .or(cfg.default_session.as_deref())
        .or(saved.last_session.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    preferred
        .and_then(|name| find_session_index(sessions, name))
        .unwrap_or(0)
}

pub(super) fn find_session_index(sessions: &[SessionEntry], name: &str) -> Option<usize> {
    sessions
        .iter()
        .position(|s| s.id.eq_ignore_ascii_case(name) || s.name.eq_ignore_ascii_case(name))
}
