use super::state::BootArgs;
use daleph_greeter_core::config::{resolve_theme_path, GreeterConfig};
use daleph_greeter_core::{GreeterState, SessionEntry, UserEntry};
use daleph_theme::ThemeConfig;
use std::path::Path;

pub(super) fn load_resolved_theme(cli_theme: Option<&Path>, cfg: &GreeterConfig) -> ThemeConfig {
    match resolve_theme_path(cli_theme, cfg) {
        Some(path) => ThemeConfig::load_from(path),
        None => ThemeConfig::load(),
    }
}

pub(super) fn pick_initial_user(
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
