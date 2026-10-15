use super::parse::is_http_url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MediaKind {
    Gif,
    WebP,
    Png,
    Jpeg,
    Bmp,
    Video,
    Html,
    Unknown,
}

pub(super) fn sniff_media_kind(bytes: &[u8]) -> MediaKind {
    if bytes.len() >= 6 && (&bytes[..6] == b"GIF87a" || &bytes[..6] == b"GIF89a") {
        return MediaKind::Gif;
    }
    if bytes.len() >= 8 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
        return MediaKind::Png;
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return MediaKind::Jpeg;
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return MediaKind::WebP;
    }
    if bytes.len() >= 2 && &bytes[..2] == b"BM" {
        return MediaKind::Bmp;
    }
    if (bytes.len() >= 12 && &bytes[4..8] == b"ftyp")
        || (bytes.len() >= 4 && &bytes[..4] == b"\x1A\x45\xDF\xA3")
    {
        return MediaKind::Video;
    }
    sniff_html_kind(bytes)
}

fn sniff_html_kind(bytes: &[u8]) -> MediaKind {
    let sample_len = bytes.len().min(4096);
    let sample = String::from_utf8_lossy(&bytes[..sample_len]).to_ascii_lowercase();
    if sample.contains("<!doctype")
        || sample.contains("<html")
        || sample.contains("<head")
        || sample.contains("<meta")
        || sample.contains("<body")
    {
        MediaKind::Html
    } else {
        MediaKind::Unknown
    }
}

pub(super) fn url_path_lower(url: &str) -> String {
    let without_frag = url.split('#').next().unwrap_or(url);
    let without_query = without_frag.split('?').next().unwrap_or(without_frag);
    without_query.to_ascii_lowercase()
}

#[rustfmt::skip]
const MEDIA_URL_HINTS: &[&str] = &[
    "gif", "sticker", "clip", "meme", "media", "image", "img", "photo", "pic",
    "attachment", "uploads", "klipy", "tenor", "giphy", "gph.is", "imgur",
    "gfycat", "redgifs", "discordapp", "discord.com", "discord.gg", "twimg",
    "twitter.com", "x.com", "fxtwitter", "vxtwitter", "bsky.app", "redd.it",
    "reddit.com", "teams", "sharepoint", "imgflip", "catbox", "ibb.co",
    "postimg", "gyazo", "prnt.sc", "prntscr", "lightshot", "paste.pics",
    "flickr", "unsplash", "wallhaven", "deviantart", "artstation", "pixiv",
    "pinterest", "steamcommunity", "wikimedia",
    ".png", ".jpg", ".jpeg", ".webp", ".mp4", ".webm",
];

const TWITTER_PREFIXES: &[&str] = &[
    "https://x.com/",
    "https://www.x.com/",
    "https://twitter.com/",
    "https://www.twitter.com/",
    "https://mobile.twitter.com/",
];

pub(super) fn looks_like_media_page_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    MEDIA_URL_HINTS.iter().any(|k| lower.contains(k))
}

pub(super) fn is_webpage_shortlink(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("https://tenor.com/")
        || lower.starts_with("http://tenor.com/")
        || lower.starts_with("https://www.tenor.com/")
        || lower.starts_with("http://www.tenor.com/")
}

pub(super) fn is_generic_site_logo(url: &str) -> bool {
    let pl = url_path_lower(url);
    pl.ends_with("/logo.png")
        || pl.ends_with("/logo.jpg")
        || pl.ends_with("/logo.svg")
        || pl.contains("favicon")
        || pl.contains("apple-touch-icon")
}

pub(super) fn normalize_remote_media_url(url: &str) -> String {
    let trimmed = url.trim();
    if let Some(discord) = normalize_discord_media_url(trimmed) {
        return discord;
    }
    if let Some(compact_gif) = normalize_tenor_or_giphy_url(trimmed) {
        return compact_gif;
    }
    if url_path_lower(trimmed).ends_with(".gifv") && trimmed.len() > 5 {
        if let Some(base) = trimmed
            .strip_suffix(".gifv")
            .or_else(|| trimmed.strip_suffix(".GIFV"))
        {
            return format!("{base}.mp4");
        }
    }
    for prefix in TWITTER_PREFIXES {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            if rest.contains("/status/") {
                return format!("https://fxtwitter.com/{rest}");
            }
        }
    }
    trimmed.to_string()
}

fn normalize_discord_media_url(trimmed: &str) -> Option<String> {
    let proxy = if let Some(rest) = trimmed.strip_prefix("https://cdn.discordapp.com/attachments/")
    {
        format!("https://media.discordapp.net/attachments/{rest}")
    } else if trimmed.starts_with("https://media.discordapp.net/") {
        trimmed.to_string()
    } else {
        return None;
    };
    if proxy.contains("animated=true") {
        return Some(proxy);
    }
    let sep = if proxy.contains('?') { '&' } else { '?' };
    if proxy.contains("/attachments/") && !proxy.contains("width=") {
        Some(format!("{proxy}{sep}width=280&height=150&animated=true"))
    } else {
        Some(format!("{proxy}{sep}animated=true"))
    }
}

fn normalize_tenor_or_giphy_url(trimmed: &str) -> Option<String> {
    if (trimmed.contains("tenor.com/") || trimmed.contains("tenor.co/"))
        && trimmed.contains("AAAAC/")
    {
        return Some(trimmed.replacen("AAAAC/", "AAAAM/", 1));
    }
    if trimmed.contains("giphy.com/") && trimmed.ends_with("/giphy.gif") {
        if let Some(base) = trimmed.strip_suffix("/giphy.gif") {
            return Some(format!("{base}/200w.gif"));
        }
    }
    None
}

pub(super) fn extract_first_http_url(text: &str) -> Option<String> {
    let mut rest = text;
    let mut first_url = None;
    while let Some(start) = find_next_http_start(rest) {
        let slice = &rest[start..];
        let end = slice
            .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\''))
            .unwrap_or(slice.len());
        let url = slice[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']']);
        if url.len() > "https://a.b".len() {
            if looks_like_media_page_url(url) {
                return Some(url.to_string());
            }
            if first_url.is_none() {
                first_url = Some(url.to_string());
            }
        }
        rest = &slice[end..];
    }
    first_url
}

fn find_next_http_start(text: &str) -> Option<usize> {
    match (text.find("https://"), text.find("http://")) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

pub(super) fn resolve_relative_url(base_url: &str, candidate: &str) -> Option<String> {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return None;
    }
    if is_http_url(trimmed) {
        return Some(trimmed.to_string());
    }
    if trimmed.starts_with("//") {
        let scheme = if base_url.starts_with("http://") {
            "http:"
        } else {
            "https:"
        };
        return Some(format!("{scheme}{trimmed}"));
    }
    if trimmed.starts_with('/') {
        if let Some(pos) = base_url.find("://") {
            let after_scheme = &base_url[pos + 3..];
            let host = after_scheme.split('/').next().unwrap_or(after_scheme);
            let scheme = &base_url[..pos];
            return Some(format!("{scheme}://{host}{trimmed}"));
        }
    }
    None
}
