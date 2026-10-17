use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;
use zbus::Connection;

use super::dbus::{DalephControlIface, FdoNotificationsIface};
use super::storage;
use super::types::{NotificationItem, NotificationMedia, NotificationsStatus};
use super::{FDO_PATH, MAX_STORED_NOTIFICATIONS};

#[derive(Default)]
pub(super) struct SharedInner {
    next_id: u32,
    pub dnd: bool,
    pub unread_count: usize,
    pub items: Vec<NotificationItem>,
}

impl SharedInner {
    pub(super) fn snapshot(&self, is_primary_host: bool) -> NotificationsStatus {
        NotificationsStatus {
            available: true,
            is_primary_host,
            dnd: self.dnd,
            unread_count: self.unread_count,
            items: self.items.clone(),
        }
    }

    pub(super) fn alloc_id(&mut self, replaces_id: u32) -> u32 {
        if replaces_id != 0 {
            return replaces_id;
        }
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.next_id
    }

    pub(super) fn remove_by_id(&mut self, id: u32) -> Vec<NotificationItem> {
        let mut removed = Vec::new();
        let mut i = 0;
        while i < self.items.len() {
            if self.items[i].id == id {
                removed.push(self.items.remove(i));
            } else {
                i += 1;
            }
        }
        for stored in storage::remove_notification_from_file(id) {
            if !removed.iter().any(|r| r.id == stored.id) {
                removed.push(stored);
            }
        }
        removed
    }

    pub(super) fn insert_item(
        &mut self,
        mut item: NotificationItem,
    ) -> (bool, Vec<NotificationItem>) {
        self.unread_count = self.unread_count.saturating_add(1);
        let toast_visible = !self.dnd;
        item.toast_visible = toast_visible;
        let evicted = self.remove_by_id(item.id);
        storage::save_single_notification_to_file(&item);
        if toast_visible {
            self.items.insert(0, item);
            if self.items.len() > MAX_STORED_NOTIFICATIONS {
                let overflow = self.items.split_off(MAX_STORED_NOTIFICATIONS);
                for ov in overflow {
                    storage::save_single_notification_to_file(&ov);
                }
            }
        }
        (toast_visible, evicted)
    }

    pub(super) fn set_dnd(&mut self, enabled: bool) {
        self.dnd = enabled;
        if enabled {
            for mut item in self.items.drain(..) {
                item.toast_visible = false;
                storage::save_single_notification_to_file(&item);
            }
        }
    }

    pub(super) fn dismiss_toast(&mut self, id: u32) -> bool {
        let Some(pos) = self.items.iter().position(|n| n.id == id) else {
            return false;
        };
        let mut item = self.items.remove(pos);
        item.toast_visible = false;
        item.read = true;
        self.unread_count = self.unread_count.saturating_sub(1);
        storage::save_single_notification_to_file(&item);
        true
    }

    pub(super) fn clear_all(&mut self) -> (Vec<NotificationItem>, Vec<u32>) {
        self.unread_count = 0;
        let mut removed = std::mem::take(&mut self.items);
        let stored = storage::load_notifications_from_file();
        let stored_ids = stored.iter().map(|n| n.id).collect();
        for s in stored {
            if !removed.iter().any(|r| r.id == s.id) {
                removed.push(s);
            }
        }
        storage::clear_notifications_file();
        (removed, stored_ids)
    }

    pub(super) fn mark_all_read(&mut self) -> bool {
        self.unread_count = 0;
        for item in &mut self.items {
            item.read = true;
        }
        let mut stored = storage::load_notifications_from_file();
        for item in &mut stored {
            item.read = true;
        }
        storage::save_notifications_to_file(&stored);
        true
    }

    pub(super) fn mark_invoked(&mut self, id: u32) {
        if let Some(pos) = self.items.iter().position(|n| n.id == id) {
            let mut item = self.items.remove(pos);
            item.toast_visible = false;
            item.read = true;
            storage::save_single_notification_to_file(&item);
        }
    }

    pub(super) fn apply_enriched_media(
        &mut self,
        id: u32,
        ts: u64,
        new_body: Option<NotificationMedia>,
        new_icon: Option<NotificationMedia>,
    ) -> (bool, Option<NotificationMedia>, Option<NotificationMedia>) {
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|n| n.id == id && n.timestamp_secs == ts)
        {
            let old_body = new_body.and_then(|m| item.body_image.replace(m));
            let old_icon = new_icon.and_then(|m| item.icon.replace(m));
            storage::save_single_notification_to_file(item);
            (true, old_body, old_icon)
        } else {
            storage::update_enriched_media_in_file(id, ts, new_body, new_icon)
        }
    }

    pub(super) fn hide_expired_toast(&mut self, id: u32, ts: u64) -> bool {
        let Some(pos) = self
            .items
            .iter()
            .position(|n| n.id == id && n.timestamp_secs == ts && n.toast_visible)
        else {
            return false;
        };
        let mut item = self.items.remove(pos);
        item.toast_visible = false;
        storage::save_single_notification_to_file(&item);
        true
    }
}

pub(super) struct SharedState {
    inner: Mutex<SharedInner>,
    conn: Connection,
    tx: mpsc::UnboundedSender<NotificationsStatus>,
}

impl SharedState {
    pub(super) fn new(
        conn: Connection,
        tx: mpsc::UnboundedSender<NotificationsStatus>,
    ) -> Arc<Self> {
        let (unread_count, next_id) = storage::count_unread_and_max_id_in_file();
        Arc::new(Self {
            inner: Mutex::new(SharedInner {
                next_id,
                unread_count,
                ..Default::default()
            }),
            conn,
            tx,
        })
    }

    pub(super) fn lock_inner(&self) -> MutexGuard<'_, SharedInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) async fn broadcast(&self) {
        let local_snap = self.lock_inner().snapshot(true);
        let _ = self.tx.send(local_snap.clone());

        let remote_snap = NotificationsStatus {
            is_primary_host: false,
            ..local_snap
        };
        if let Ok(json) = serde_json::to_string(&remote_snap) {
            if let Ok(iface) = self
                .conn
                .object_server()
                .interface::<_, DalephControlIface>(FDO_PATH)
                .await
            {
                let _ = DalephControlIface::state_changed(iface.signal_emitter(), &json).await;
            }
        }
    }

    pub(super) async fn emit_fdo_closed(&self, id: u32, reason: u32) {
        if let Ok(iface) = self
            .conn
            .object_server()
            .interface::<_, FdoNotificationsIface>(FDO_PATH)
            .await
        {
            let _ = FdoNotificationsIface::notification_closed(iface.signal_emitter(), id, reason)
                .await;
        }
    }

    pub(super) async fn emit_fdo_action(&self, id: u32, action_key: &str) {
        if let Ok(iface) = self
            .conn
            .object_server()
            .interface::<_, FdoNotificationsIface>(FDO_PATH)
            .await
        {
            let _ =
                FdoNotificationsIface::action_invoked(iface.signal_emitter(), id, action_key).await;
        }
    }
}

pub(super) fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
