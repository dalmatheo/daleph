use std::sync::atomic::{AtomicU32, Ordering};

mod control;
mod daemon;
mod dbus;
mod fetch;
mod image_data;
mod media;
mod media_kind;
mod notify;
mod parse;
mod state;
mod storage;
mod transcode;
mod types;
mod unfurl;

#[cfg(test)]
mod tests;

pub(super) const FDO_BUS: &str = "org.freedesktop.Notifications";
pub(super) const FDO_PATH: &str = "/org/freedesktop/Notifications";
pub(super) const DALEPH_IFACE: &str = "org.daleph.Notifications";
pub(super) const MAX_STORED_NOTIFICATIONS: usize = 50;
pub const DEFAULT_EXPIRE_MS: u32 = 5_000;

static CONFIGURED_TIMEOUT_MS: AtomicU32 = AtomicU32::new(DEFAULT_EXPIRE_MS);

pub fn set_default_timeout_ms(ms: u32) {
    CONFIGURED_TIMEOUT_MS.store(ms, Ordering::Relaxed);
}

pub fn default_timeout_ms() -> u32 {
    CONFIGURED_TIMEOUT_MS.load(Ordering::Relaxed)
}

pub use control::{
    dismiss, dismiss_all, dismiss_toast, invoke_action, mark_all_read, set_default_timeout, set_dnd,
};
pub use daemon::watch;
pub use storage::load_notifications_from_file as load_stored_history;
pub use types::{
    NotificationAction, NotificationItem, NotificationMedia, NotificationUrgency,
    NotificationsStatus,
};
