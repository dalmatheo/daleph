use std::collections::HashMap;
use std::path::Path;
use zbus::zvariant::{OwnedValue, Value};

pub(super) use super::media_kind::extract_first_http_url;
use super::types::{NotificationAction, NotificationUrgency};

pub(super) fn parse_urgency(hints: &HashMap<String, OwnedValue>) -> NotificationUrgency {
    let Some(val) = hints.get("urgency") else {
        return NotificationUrgency::Normal;
    };
    let raw = u8::try_from(val)
        .ok()
        .or_else(|| u32::try_from(val).ok().and_then(|v| u8::try_from(v).ok()))
        .or_else(|| i32::try_from(val).ok().and_then(|v| u8::try_from(v).ok()));
    match raw {
        Some(0) => NotificationUrgency::Low,
        Some(2) => NotificationUrgency::Critical,
        _ => NotificationUrgency::Normal,
    }
}

pub(super) fn hint_str<'a>(hints: &'a HashMap<String, OwnedValue>, key: &str) -> Option<&'a str> {
    let val = hints.get(key)?;
    match &**val {
        Value::Str(s) => {
            let trimmed = s.as_str().trim();
            (!trimmed.is_empty()).then_some(trimmed)
        }
        _ => None,
    }
}

pub(super) fn parse_local_file_uri(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let decoded = if let Some(rest) = trimmed.strip_prefix("file://") {
        let path_part = rest.strip_prefix("localhost").unwrap_or(rest);
        percent_decode(path_part)
    } else if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        return None;
    };

    let p = Path::new(&decoded);
    (p.is_absolute() && p.is_file()).then_some(decoded)
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub(super) fn is_system_icon_path(path: &str) -> bool {
    path.starts_with("/usr/share/icons/")
        || path.starts_with("/usr/share/pixmaps/")
        || path.ends_with(".svg")
        || path.ends_with(".SVG")
}

fn handle_body_tag(
    tag: &str,
    out: &mut String,
    local_img: &mut Option<String>,
    remote_img: &mut Option<(String, bool)>,
) {
    if is_http_url(tag) {
        let decoded = decode_html_entities(tag);
        out.push_str(&decoded);
        if remote_img.is_none() {
            *remote_img = Some((decoded, false));
        }
        return;
    }
    let tag_lower = tag.to_ascii_lowercase();
    if tag_lower.starts_with("br") {
        out.push('\n');
    } else if tag_lower.starts_with("img") && local_img.is_none() {
        apply_img_tag_src(tag, local_img, remote_img);
    } else if tag_lower.starts_with('a') && !tag_lower.starts_with("abbr") && remote_img.is_none() {
        if let Some(href) = extract_html_attr(tag, "href") {
            let decoded = decode_html_entities(href);
            if is_http_url(&decoded) {
                *remote_img = Some((decoded, false));
            }
        }
    }
}

fn apply_img_tag_src(
    tag: &str,
    local_img: &mut Option<String>,
    remote_img: &mut Option<(String, bool)>,
) {
    let Some(src) = extract_html_attr(tag, "src") else {
        return;
    };
    let decoded = decode_html_entities(src);
    if let Some(local) = parse_local_file_uri(&decoded) {
        *local_img = Some(local);
        *remote_img = None;
    } else if is_http_url(&decoded) {
        *remote_img = Some((decoded, true));
    }
}

fn strip_html_tags(
    raw: &str,
    local_img: &mut Option<String>,
    remote_img: &mut Option<(String, bool)>,
) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        let after_lt = &rest[lt + 1..];
        let Some(gt) = after_lt.find('>') else {
            out.push('<');
            rest = after_lt;
            break;
        };
        handle_body_tag(after_lt[..gt].trim(), &mut out, local_img, remote_img);
        rest = &after_lt[gt + 1..];
    }
    out.push_str(rest);
    out
}

pub(super) fn parse_body_and_image(
    raw_body: &str,
) -> (String, Option<String>, Option<(String, bool)>) {
    let mut local_img = None;
    let mut remote_img = None;
    let text = strip_html_tags(raw_body, &mut local_img, &mut remote_img);
    let cleaned = decode_html_entities(&text).trim().to_string();
    if local_img.is_none() && remote_img.is_none() {
        remote_img = extract_first_http_url(&cleaned).map(|url| (url, false));
    }
    (cleaned, local_img, remote_img)
}

pub(super) fn is_http_url(s: &str) -> bool {
    let t = s.trim();
    t.starts_with("https://") || t.starts_with("http://")
}

pub(super) fn extract_html_attr<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{attr}=");
    let mut search_from = 0;
    while let Some(rel) = lower[search_from..].find(&needle) {
        let pos = search_from + rel;
        let boundary_ok = pos == 0
            || lower.as_bytes()[pos - 1].is_ascii_whitespace()
            || matches!(lower.as_bytes()[pos - 1], b'/' | b'<');
        if boundary_ok {
            let val = tag[pos + needle.len()..].trim_start();
            return if let Some(after_q) = val.strip_prefix('"') {
                after_q.split('"').next()
            } else if let Some(after_q) = val.strip_prefix('\'') {
                after_q.split('\'').next()
            } else {
                val.split_whitespace().next()
            };
        }
        search_from = pos + needle.len();
    }
    None
}

pub(super) fn decode_html_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

pub(super) fn parse_actions(raw: &[String]) -> Vec<NotificationAction> {
    let mut actions = Vec::new();
    for pair in raw.as_chunks::<2>().0 {
        let (key, label) = (pair[0].trim(), pair[1].trim());
        if key.is_empty() {
            continue;
        }
        let display = match (label.is_empty(), key) {
            (true, "default") => "Open",
            (true, k) => k,
            (false, _) => label,
        };
        actions.push(NotificationAction {
            key: key.to_string(),
            label: display.to_string(),
        });
    }
    actions
}

pub(super) fn compute_expire_ms(
    urgency: NotificationUrgency,
    expire_timeout: i32,
    default_timeout_ms: u32,
) -> u32 {
    if urgency == NotificationUrgency::Critical || expire_timeout == 0 || default_timeout_ms == 0 {
        0
    } else if expire_timeout < 0 {
        default_timeout_ms.clamp(500, 120_000)
    } else {
        (expire_timeout as u32).clamp(500, 120_000)
    }
}
