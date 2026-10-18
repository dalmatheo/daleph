use std::collections::HashMap;
use std::sync::Weak;
use zbus::interface;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::OwnedValue;

use super::notify::{handle_notify, NotifyParams};
use super::set_default_timeout_ms;
use super::state::SharedState;

pub(super) struct FdoNotificationsIface {
    pub(super) state: Weak<SharedState>,
}

#[interface(name = "org.freedesktop.Notifications")]
impl FdoNotificationsIface {
    fn get_capabilities(&self) -> Vec<String> {
        vec![
            "body".to_string(),
            "body-markup".to_string(),
            "body-images".to_string(),
            "actions".to_string(),
            "persistence".to_string(),
            "icon-static".to_string(),
        ]
    }

    fn get_server_information(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        ("daleph", "daleph", env!("CARGO_PKG_VERSION"), "1.2")
    }

    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
    ) -> u32 {
        let Some(state) = self.state.upgrade() else {
            return 0;
        };
        let params = NotifyParams {
            app_name,
            replaces_id,
            app_icon,
            summary,
            body,
            actions,
            hints,
            expire_timeout,
        };
        handle_notify(state, params).await
    }

    async fn close_notification(&self, id: u32) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        let hid_toast = state.lock_inner().dismiss_toast(id);
        state.emit_fdo_closed(id, 3).await;
        if hid_toast {
            state.broadcast().await;
        }
    }

    #[zbus(signal)]
    pub(super) async fn notification_closed(
        emitter: &SignalEmitter<'_>,
        id: u32,
        reason: u32,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    pub(super) async fn action_invoked(
        emitter: &SignalEmitter<'_>,
        id: u32,
        action_key: &str,
    ) -> zbus::Result<()>;
}

pub(super) struct DalephControlIface {
    pub(super) state: Weak<SharedState>,
}

#[interface(name = "org.daleph.Notifications")]
impl DalephControlIface {
    pub(super) fn get_state(&self) -> String {
        let Some(state) = self.state.upgrade() else {
            return String::new();
        };
        let snap = state.lock_inner().snapshot(false);
        serde_json::to_string(&snap).unwrap_or_default()
    }

    fn set_default_timeout(&self, timeout_ms: u32) {
        set_default_timeout_ms(timeout_ms);
    }

    async fn set_dnd(&self, enabled: bool) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        state.lock_inner().set_dnd(enabled);
        state.broadcast().await;
    }

    async fn dismiss_toast(&self, id: u32) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        if state.lock_inner().dismiss_toast(id) {
            state.broadcast().await;
        }
    }

    async fn dismiss(&self, id: u32) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        let removed = state.lock_inner().remove_by_id(id);
        if !removed.is_empty() {
            for old in removed {
                old.cleanup_temp_files();
            }
            state.emit_fdo_closed(id, 2).await;
            state.broadcast().await;
        }
    }

    async fn dismiss_all(&self) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        let (removed, stored_ids) = state.lock_inner().clear_all();
        for item in removed {
            let id = item.id;
            item.cleanup_temp_files();
            state.emit_fdo_closed(id, 2).await;
        }
        for id in stored_ids {
            state.emit_fdo_closed(id, 2).await;
        }
        state.broadcast().await;
    }

    async fn mark_all_read(&self) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        if state.lock_inner().mark_all_read() {
            state.broadcast().await;
        }
    }

    async fn invoke_action(&self, id: u32, action_key: String) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        state.lock_inner().mark_invoked(id);
        state.emit_fdo_action(id, &action_key).await;
        state.broadcast().await;
    }

    #[zbus(signal)]
    pub(super) async fn state_changed(
        emitter: &SignalEmitter<'_>,
        state_json: &str,
    ) -> zbus::Result<()>;
}
