use std::fs;
use std::path::PathBuf;

use super::types::{NotificationItem, NotificationMedia};
use super::MAX_STORED_NOTIFICATIONS;

pub(super) fn storage_file_path() -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("daleph").join("notifications.json")
}

pub fn load_notifications_from_file() -> Vec<NotificationItem> {
    let path = storage_file_path();
    let Ok(data) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub(super) fn save_notifications_to_file(items: &[NotificationItem]) {
    let path = storage_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let limit = items.len().min(MAX_STORED_NOTIFICATIONS);
    let to_save = &items[..limit];
    let Ok(json) = serde_json::to_string(to_save) else {
        return;
    };
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, json.as_bytes()).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}

pub(super) fn save_single_notification_to_file(item: &NotificationItem) {
    let mut stored = item.clone();
    stored.toast_visible = false;
    let mut items = load_notifications_from_file();
    if let Some(pos) = items.iter().position(|n| n.id == stored.id) {
        items[pos] = stored;
    } else {
        items.insert(0, stored);
    }
    save_notifications_to_file(&items);
}

pub(super) fn update_enriched_media_in_file(
    id: u32,
    ts: u64,
    new_body: Option<NotificationMedia>,
    new_icon: Option<NotificationMedia>,
) -> (bool, Option<NotificationMedia>, Option<NotificationMedia>) {
    let mut items = load_notifications_from_file();
    let Some(item) = items
        .iter_mut()
        .find(|n| n.id == id && n.timestamp_secs == ts)
    else {
        return (false, new_body, new_icon);
    };
    let old_body = new_body.and_then(|m| item.body_image.replace(m));
    let old_icon = new_icon.and_then(|m| item.icon.replace(m));
    save_notifications_to_file(&items);
    (true, old_body, old_icon)
}

pub(super) fn remove_notification_from_file(id: u32) -> Vec<NotificationItem> {
    let mut items = load_notifications_from_file();
    let mut removed = Vec::new();
    let mut i = 0;
    while i < items.len() {
        if items[i].id == id {
            removed.push(items.remove(i));
        } else {
            i += 1;
        }
    }
    if !removed.is_empty() {
        save_notifications_to_file(&items);
    }
    removed
}

pub(super) fn clear_notifications_file() {
    let path = storage_file_path();
    let _ = fs::remove_file(path);
}

pub(super) fn count_unread_and_max_id_in_file() -> (usize, u32) {
    let items = load_notifications_from_file();
    let unread = items.iter().filter(|n| !n.read).count();
    let max_id = items.iter().map(|n| n.id).max().unwrap_or(0);
    (unread, max_id)
}
