use super::auth::AuthResult;
use daleph_greeter_core::PowerAction;
use iced_layershell::to_layer_message;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutAction {
    CycleLayout,
    CycleSession,
    CycleBackground,
    Escape,
}

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    LockoutTick,
    UsernameChanged(String),
    SelectUser(String),
    CycleUser(isize),
    ToggleCustomUser,
    PasswordChanged(String),
    TogglePasswordVisible,
    CycleSession,
    CycleLayout,
    CycleBackground,
    BackgroundDecoded(PathBuf, Option<(u32, u32, Vec<u8>)>),
    Submit,
    AuthOutcome(Result<AuthResult, String>),
    RequestPower(PowerAction),
    ConfirmPower,
    CancelPower,
    FocusPassword,
    ClearBanner,
    Shortcut(ShortcutAction),
    Noop,
}
