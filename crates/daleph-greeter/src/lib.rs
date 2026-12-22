pub mod background;
pub mod config;
pub mod hyprland_kb;
pub mod ipc;
pub mod keyboard;
pub mod leds;
pub mod pam;
pub mod power;
pub mod secret;
pub mod sessions;
pub mod state;
#[cfg(test)]
mod tests;
pub mod users;
pub mod wallpaper;

pub use background::{decode_background_rgba, BackgroundPlan};
pub use config::GreeterConfig;
pub use hyprland_kb::{
    apply_layouts_to_hyprland, query_active_hyprland_layout, switch_hyprland_layout,
};
pub use ipc::{AuthMessageType, ErrorType, GreetdClient, Request, Response};
pub use keyboard::{build_layout_list, detect_system_layout, KeyboardLayout};
pub use leds::{read_lock_indicators, LockIndicators};
pub use pam::{detect_fingerprint_pam, is_fingerprint_prompt, pam_config_has_fprintd};
pub use power::{exit_compositor, run_power_action, PowerAction};
pub use secret::{zeroize_bytes, zeroize_string, SecretString};
pub use sessions::{build_session_env, scan_sessions, shell_split_exec, SessionEntry, SessionType};
pub use state::GreeterState;
pub use users::{load_human_users, parse_passwd, UserEntry};
pub use wallpaper::{
    apply_wallpaper, clear_wallpaper, WallpaperError, WallpaperUpdate, SYSTEM_GREETER_CONFIG,
    SYSTEM_GREETER_DIR,
};
