pub mod background;
pub mod config;
pub mod hyprland_kb;
pub mod ipc;
pub mod keyboard;
pub mod power;
pub mod sessions;
#[cfg(test)]
mod tests;
pub mod users;

pub use background::{decode_background_rgba, BackgroundPlan};
pub use config::GreeterConfig;
pub use hyprland_kb::{
    apply_layouts_to_hyprland, query_active_hyprland_layout, switch_hyprland_layout,
};
pub use ipc::{AuthMessageType, ErrorType, GreetdClient, Request, Response};
pub use keyboard::{build_layout_list, detect_system_layout, KeyboardLayout};
pub use power::{exit_compositor, run_power_action, PowerAction};
pub use sessions::{
    build_session_env, scan_sessions, shell_split_exec, GreeterState, SessionEntry, SessionType,
};
pub use users::{load_human_users, parse_passwd, UserEntry};
