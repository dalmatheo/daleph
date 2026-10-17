use std::path::Path;
use std::process::Stdio;
use std::sync::OnceLock;
use tokio::process::Command as TokioCommand;
use tokio::sync::Semaphore;

use super::media::{media_cache_dir, next_media_seq};
use super::media_kind::normalize_remote_media_url;
use super::parse::is_http_url;
use super::transcode::transcode_to_frames_or_png;
use super::types::NotificationMedia;
use super::unfurl::{extract_html_media_url, sniff_media_kind, MediaKind};

const MAX_REMOTE_BYTES: usize = 20 * 1024 * 1024;
const CURL_BASE_ARGS: &[&str] = &[
    "-sSL",
    "--compressed",
    "--proto",
    "=http,https",
    "--proto-redir",
    "=http,https",
    "--connect-timeout",
    "3",
    "--max-time",
    "10",
    "--max-redirs",
    "5",
    "--max-filesize",
    "20971520",
    "-A",
    "Mozilla/5.0 (compatible; Discordbot/2.0; +https://discordapp.com) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
    "-H",
    "Accept: image/gif, image/png, image/jpeg, image/apng, video/mp4, video/webm, text/html;q=0.9, image/webp;q=0.8, */*;q=0.5",
    "--",
];

async fn curl_fetch_bytes(url: &str) -> Option<Vec<u8>> {
    if !is_http_url(url) {
        return None;
    }
    let out = TokioCommand::new("curl")
        .args(CURL_BASE_ARGS)
        .arg(url)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .await
        .ok()?;
    if !out.status.success() || out.stdout.is_empty() || out.stdout.len() > MAX_REMOTE_BYTES {
        return None;
    }
    Some(out.stdout)
}

fn media_extension(kind: MediaKind) -> Option<&'static str> {
    match kind {
        MediaKind::Gif => Some("gif"),
        MediaKind::WebP => Some("webp"),
        MediaKind::Png => Some("png"),
        MediaKind::Jpeg => Some("jpg"),
        MediaKind::Bmp => Some("bmp"),
        MediaKind::Video => Some("mp4"),
        MediaKind::Html | MediaKind::Unknown => None,
    }
}

fn write_media_temp_file(id: u32, bytes: &[u8], ext: &str) -> Option<std::path::PathBuf> {
    let dir = media_cache_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let tmp_in = dir.join(format!("notif-{id}-{}-in.{ext}", next_media_seq()));
    std::fs::write(&tmp_in, bytes).ok()?;
    Some(tmp_in)
}

async fn materialize_media_bytes(
    id: u32,
    bytes: &[u8],
    kind: MediaKind,
    is_icon: bool,
) -> Option<NotificationMedia> {
    let ext = media_extension(kind)?;
    let tmp_in = write_media_temp_file(id, bytes, ext)?;
    let (max_w, max_h) = if is_icon { (64, 64) } else { (280, 150) };
    let needs_transcode = matches!(kind, MediaKind::Gif | MediaKind::WebP | MediaKind::Video);
    let animate = needs_transcode && !is_icon;

    if needs_transcode || bytes.len() > 128 * 1024 {
        if let Some(conv) = transcode_to_frames_or_png(id, &tmp_in, max_w, max_h, animate).await {
            let _ = std::fs::remove_file(&tmp_in);
            return Some(conv);
        }
    }
    if matches!(kind, MediaKind::WebP | MediaKind::Video) {
        let _ = std::fs::remove_file(&tmp_in);
        return None;
    }
    Some(NotificationMedia::TempFile(
        tmp_in.to_string_lossy().into_owned(),
    ))
}

pub(super) async fn fetch_remote_media(
    id: u32,
    url: &str,
    explicit_img: bool,
    is_icon: bool,
) -> Option<NotificationMedia> {
    static FETCH_SEM: OnceLock<Semaphore> = OnceLock::new();
    let _permit = FETCH_SEM
        .get_or_init(|| Semaphore::new(4))
        .acquire()
        .await
        .ok()?;
    fetch_and_unfurl_loop(id, url, explicit_img, is_icon).await
}

async fn fetch_and_unfurl_loop(
    id: u32,
    url: &str,
    explicit_img: bool,
    is_icon: bool,
) -> Option<NotificationMedia> {
    let mut current_url = normalize_remote_media_url(url);
    for _depth in 0..2 {
        let bytes = curl_fetch_bytes(&current_url).await?;
        match sniff_media_kind(&bytes) {
            MediaKind::Html => {
                let html = String::from_utf8_lossy(&bytes);
                let next = extract_html_media_url(&html, &current_url, explicit_img)?;
                current_url = normalize_remote_media_url(&next);
            }
            MediaKind::Unknown => return None,
            kind => return materialize_media_bytes(id, &bytes, kind, is_icon).await,
        }
    }
    let bytes = curl_fetch_bytes(&current_url).await?;
    match sniff_media_kind(&bytes) {
        MediaKind::Html | MediaKind::Unknown => None,
        kind => materialize_media_bytes(id, &bytes, kind, is_icon).await,
    }
}

pub(super) async fn maybe_transcode_local_media(
    id: u32,
    path: &str,
    is_icon: bool,
) -> Option<NotificationMedia> {
    let p = Path::new(path);
    let head = tokio::fs::read(p).await.ok()?;
    let kind = sniff_media_kind(&head);
    match kind {
        MediaKind::WebP | MediaKind::Gif => {
            let (max_w, max_h) = if is_icon { (64, 64) } else { (280, 150) };
            transcode_to_frames_or_png(id, p, max_w, max_h, !is_icon).await
        }
        MediaKind::Png | MediaKind::Jpeg | MediaKind::Bmp if path.starts_with("/tmp/") => {
            materialize_media_bytes(id, &head, kind, is_icon).await
        }
        _ => None,
    }
}
