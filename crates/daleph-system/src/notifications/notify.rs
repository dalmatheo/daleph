use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use zbus::zvariant::OwnedValue;

use super::default_timeout_ms;
use super::fetch::{fetch_remote_media, maybe_transcode_local_media};
use super::media::{resolve_media, MediaInput, ResolvedMedia};
use super::parse::{
    compute_expire_ms, extract_first_http_url, parse_actions, parse_body_and_image, parse_urgency,
};
use super::state::{now_unix_secs, SharedState};
use super::types::{NotificationItem, NotificationMedia};

pub(super) struct NotifyParams {
    pub app_name: String,
    pub replaces_id: u32,
    pub app_icon: String,
    pub summary: String,
    pub body: String,
    pub actions: Vec<String>,
    pub hints: HashMap<String, OwnedValue>,
    pub expire_timeout: i32,
}

struct EnrichmentTargets {
    remote_body: Option<(String, bool)>,
    remote_icon: Option<String>,
    local_body: Option<String>,
    local_icon: Option<String>,
}

impl EnrichmentTargets {
    fn from_resolved(resolved: &ResolvedMedia) -> Self {
        let local_icon = match &resolved.avatar_or_icon {
            Some(NotificationMedia::File(p)) => Some(p.clone()),
            _ => None,
        };
        let local_body = match &resolved.body_image {
            Some(NotificationMedia::File(p)) => Some(p.clone()),
            _ => None,
        };
        Self {
            remote_body: resolved.remote_body_url.clone(),
            remote_icon: resolved.remote_icon_url.clone(),
            local_body,
            local_icon,
        }
    }

    fn is_empty(&self) -> bool {
        self.remote_body.is_none()
            && self.remote_icon.is_none()
            && self.local_body.is_none()
            && self.local_icon.is_none()
    }
}

async fn resolve_enrichment_slot(
    id: u32,
    remote: Option<(String, bool)>,
    local: Option<String>,
    is_icon: bool,
) -> Option<NotificationMedia> {
    if let Some((url, explicit)) = remote {
        fetch_remote_media(id, &url, explicit, is_icon).await
    } else if let Some(path) = local {
        maybe_transcode_local_media(id, &path, is_icon).await
    } else {
        None
    }
}

async fn enrich_media(state: Arc<SharedState>, id: u32, ts: u64, targets: EnrichmentTargets) {
    let (new_body, new_icon) = tokio::join!(
        resolve_enrichment_slot(id, targets.remote_body, targets.local_body, false),
        resolve_enrichment_slot(
            id,
            targets.remote_icon.map(|u| (u, true)),
            targets.local_icon,
            true,
        ),
    );

    if new_body.is_none() && new_icon.is_none() {
        return;
    }

    let (updated, orphan_body, orphan_icon) = state
        .lock_inner()
        .apply_enriched_media(id, ts, new_body, new_icon);
    if let Some(m) = orphan_body {
        m.cleanup_temp();
    }
    if let Some(m) = orphan_icon {
        m.cleanup_temp();
    }
    if updated {
        state.broadcast().await;
    }
}

fn spawn_toast_expiry(state: Arc<SharedState>, id: u32, ts: u64, expire_ms: u32) {
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(expire_ms as u64)).await;
        if state.lock_inner().hide_expired_toast(id, ts) {
            state.broadcast().await;
        }
    });
}

fn clean_app_name(raw: &str) -> String {
    match raw.trim() {
        "" => "Notification".to_string(),
        name => name.to_string(),
    }
}

fn resolve_item_media(
    id: u32,
    app_name: &str,
    params: &NotifyParams,
) -> (String, ResolvedMedia, EnrichmentTargets) {
    let (body, inline_local_img, mut inline_remote_url) = parse_body_and_image(&params.body);
    if inline_local_img.is_none() && inline_remote_url.is_none() {
        inline_remote_url = extract_first_http_url(&params.summary).map(|u| (u, false));
    }
    let resolved = resolve_media(MediaInput {
        id,
        app_name,
        raw_app_icon: &params.app_icon,
        hints: &params.hints,
        inline_local_img,
        inline_remote_url,
    });
    let targets = EnrichmentTargets::from_resolved(&resolved);
    (body, resolved, targets)
}

fn build_item(id: u32, ts: u64, params: &NotifyParams) -> (NotificationItem, EnrichmentTargets) {
    let urgency = parse_urgency(&params.hints);
    let expire_ms = compute_expire_ms(urgency, params.expire_timeout, default_timeout_ms());
    let app_name = clean_app_name(&params.app_name);
    let (body, resolved, targets) = resolve_item_media(id, &app_name, params);
    let item = NotificationItem {
        id,
        app_name,
        summary: params.summary.trim().to_string(),
        body,
        urgency,
        actions: parse_actions(&params.actions),
        app_icon: resolved.app_badge,
        icon: resolved.avatar_or_icon,
        body_image: resolved.body_image,
        timestamp_secs: ts,
        expire_ms,
        toast_visible: false,
        read: false,
    };
    (item, targets)
}

pub(super) async fn handle_notify(state: Arc<SharedState>, params: NotifyParams) -> u32 {
    let id = state.lock_inner().alloc_id(params.replaces_id);
    let ts = now_unix_secs();
    let (item, targets) = build_item(id, ts, &params);
    let expire_ms = item.expire_ms;

    let (show_toast, evicted) = state.lock_inner().insert_item(item);
    for old in evicted {
        old.cleanup_temp_files();
    }
    state.broadcast().await;

    let has_remote_body = targets.remote_body.is_some();
    if !targets.is_empty() {
        tokio::spawn(enrich_media(Arc::clone(&state), id, ts, targets));
    }
    if show_toast && expire_ms > 0 {
        let effective_ms = if has_remote_body {
            expire_ms.saturating_add(4_000)
        } else {
            expire_ms
        };
        spawn_toast_expiry(state, id, ts, effective_ms);
    }
    id
}
