use super::auth::AuthEvent;
use daleph_greeter_core::{LockIndicators, PowerAction};
use iced_layershell::to_layer_message;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutAction {
    CycleLayout,
    CycleSession,
    CycleBackground,
    Fingerprint,
    Escape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockKey {
    Caps,
    Num,
}

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    LockoutTick,
    LockKeyToggled(LockKey),
    LockIndicatorsSynced(LockIndicators),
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
    StartFingerprintAuth,
    CancelAuth,
    AuthEvent(u64, AuthEvent),
    RequestPower(PowerAction),
    ConfirmPower,
    CancelPower,
    FocusPassword,
    ClearBanner,
    Shortcut(ShortcutAction),
    Noop,
}
