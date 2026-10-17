use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use zbus::zvariant::OwnedValue;

use super::image_data::{downscale_rgba, parse_image_data};
use super::parse::{hint_str, is_http_url, is_system_icon_path, parse_local_file_uri};
use super::types::NotificationMedia;

static MEDIA_SEQ: AtomicU64 = AtomicU64::new(1);

pub(super) fn next_media_seq() -> u64 {
    MEDIA_SEQ.fetch_add(1, Ordering::Relaxed)
}

pub(super) fn media_cache_dir() -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("daleph").join("notif-media")
}

pub(super) fn cleanup_stale_media_dir() {
    let dir = media_cache_dir();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let _ = std::fs::remove_dir_all(path);
            } else {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

fn write_temp_rgba(id: u32, width: u32, height: u32, rgba: &[u8]) -> Option<NotificationMedia> {
    let dir = media_cache_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let seq = next_media_seq();
    let path = dir.join(format!("notif-{id}-{seq}.rgba"));
    std::fs::write(&path, rgba).ok()?;
    Some(NotificationMedia::RawRgbaFile {
        path: path.to_string_lossy().into_owned(),
        width,
        height,
    })
}

pub(super) struct ResolvedMedia {
    pub app_badge: Option<NotificationMedia>,
    pub avatar_or_icon: Option<NotificationMedia>,
    pub body_image: Option<NotificationMedia>,
    pub remote_body_url: Option<(String, bool)>,
    pub remote_icon_url: Option<String>,
}

fn resolve_app_badge(
    app_name: &str,
    app_icon_trimmed: &str,
    has_icon_uri: bool,
    hints: &HashMap<String, OwnedValue>,
) -> Option<NotificationMedia> {
    if let Some(entry) = hint_str(hints, "desktop-entry") {
        return Some(NotificationMedia::IconName(entry.to_string()));
    }
    if !app_icon_trimmed.is_empty() && !has_icon_uri {
        return Some(NotificationMedia::IconName(app_icon_trimmed.to_string()));
    }
    if !app_name.eq_ignore_ascii_case("notification") {
        let guess = app_name.trim().to_ascii_lowercase().replace(' ', "-");
        return (!guess.is_empty()).then_some(NotificationMedia::IconName(guess));
    }
    None
}

pub(super) struct MediaInput<'a> {
    pub id: u32,
    pub app_name: &'a str,
    pub raw_app_icon: &'a str,
    pub hints: &'a HashMap<String, OwnedValue>,
    pub inline_local_img: Option<String>,
    pub inline_remote_url: Option<(String, bool)>,
}

fn store_raw_image(id: u32, w: u32, h: u32, rgba: Vec<u8>, resolved: &mut ResolvedMedia) {
    let aspect = (w.max(h) as f32) / (w.min(h).max(1) as f32);
    let is_avatar_shape = w.max(h) <= 256 || aspect <= 1.25;
    if is_avatar_shape && (resolved.avatar_or_icon.is_none() || resolved.remote_body_url.is_some())
    {
        let (dw, dh, small) = downscale_rgba(w, h, rgba, 64, 64);
        resolved.avatar_or_icon = write_temp_rgba(id, dw, dh, &small);
    } else {
        let (dw, dh, scaled) = downscale_rgba(w, h, rgba, 320, 180);
        let slot = if resolved.body_image.is_none() && resolved.remote_body_url.is_none() {
            &mut resolved.body_image
        } else {
            &mut resolved.avatar_or_icon
        };
        *slot = write_temp_rgba(id, dw, dh, &scaled);
    }
}

fn apply_raw_image_hints(
    id: u32,
    hints: &HashMap<String, OwnedValue>,
    resolved: &mut ResolvedMedia,
) {
    let raw_img = hints
        .get("image-data")
        .or_else(|| hints.get("image_data"))
        .and_then(parse_image_data);
    if let Some((w, h, rgba)) = raw_img {
        store_raw_image(id, w, h, rgba, resolved);
    }
    if resolved.avatar_or_icon.is_none() {
        if let Some((w, h, rgba)) = hints.get("icon_data").and_then(parse_image_data) {
            let (dw, dh, small) = downscale_rgba(w, h, rgba, 64, 64);
            resolved.avatar_or_icon = write_temp_rgba(id, dw, dh, &small);
        }
    }
}

fn apply_image_path_hint(hints: &HashMap<String, OwnedValue>, resolved: &mut ResolvedMedia) {
    let Some(hint_path) = hint_str(hints, "image-path").or_else(|| hint_str(hints, "image_path"))
    else {
        return;
    };
    if let Some(local) = parse_local_file_uri(hint_path) {
        let use_as_icon = is_system_icon_path(&local)
            || resolved.avatar_or_icon.is_none()
            || resolved.remote_body_url.is_some();
        if use_as_icon {
            resolved
                .avatar_or_icon
                .get_or_insert(NotificationMedia::File(local));
        } else if resolved.body_image.is_none() {
            resolved.body_image = Some(NotificationMedia::File(local));
        }
    } else if is_http_url(hint_path) {
        if resolved.body_image.is_none() && resolved.remote_body_url.is_none() {
            resolved.remote_body_url = Some((hint_path.to_string(), true));
        } else if resolved.avatar_or_icon.is_none() && resolved.remote_icon_url.is_none() {
            resolved.remote_icon_url = Some(hint_path.to_string());
        }
    } else {
        resolved
            .avatar_or_icon
            .get_or_insert_with(|| NotificationMedia::IconName(hint_path.to_string()));
    }
}

pub(super) fn resolve_media(input: MediaInput<'_>) -> ResolvedMedia {
    let app_icon_trimmed = input.raw_app_icon.trim();
    let app_icon_file = parse_local_file_uri(app_icon_trimmed);
    let app_icon_remote = is_http_url(app_icon_trimmed).then(|| app_icon_trimmed.to_string());
    let has_uri = app_icon_file.is_some() || app_icon_remote.is_some();

    let mut resolved = ResolvedMedia {
        app_badge: resolve_app_badge(input.app_name, app_icon_trimmed, has_uri, input.hints),
        avatar_or_icon: None,
        body_image: input.inline_local_img.map(NotificationMedia::File),
        remote_body_url: input.inline_remote_url,
        remote_icon_url: app_icon_remote,
    };

    apply_raw_image_hints(input.id, input.hints, &mut resolved);
    apply_image_path_hint(input.hints, &mut resolved);

    if resolved.avatar_or_icon.is_none() {
        resolved.avatar_or_icon = app_icon_file
            .map(NotificationMedia::File)
            .or_else(|| resolved.app_badge.clone());
    }
    if resolved.body_image.is_some() {
        resolved.remote_body_url = None;
    }
    resolved
}
