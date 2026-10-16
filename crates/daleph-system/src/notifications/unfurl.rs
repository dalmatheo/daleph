use super::media_kind::{
    is_generic_site_logo, is_webpage_shortlink, looks_like_media_page_url, resolve_relative_url,
    url_path_lower,
};
pub(super) use super::media_kind::{sniff_media_kind, MediaKind};
use super::parse::{decode_html_entities, extract_html_attr};

fn extract_meta_kv(tag: &str) -> Option<(String, &str)> {
    let key = extract_html_attr(tag, "property")
        .or_else(|| extract_html_attr(tag, "name"))
        .or_else(|| extract_html_attr(tag, "itemprop"))?
        .trim()
        .to_ascii_lowercase();
    let content = extract_html_attr(tag, "content")?;
    Some((key, content))
}

fn is_og_image(key: &str) -> bool {
    matches!(
        key,
        "og:image"
            | "og:image:secure_url"
            | "og:image:url"
            | "twitter:image"
            | "twitter:image:src"
            | "image"
            | "contenturl"
            | "thumbnailurl"
    )
}

fn is_og_video(key: &str) -> bool {
    matches!(
        key,
        "og:video"
            | "og:video:secure_url"
            | "og:video:url"
            | "og:video:stream"
            | "twitter:player:stream"
    )
}

#[derive(Default)]
struct HtmlMediaCandidates {
    gifs: Vec<String>,
    webps: Vec<String>,
    videos: Vec<String>,
    images: Vec<String>,
    has_media_og_type: bool,
}

impl HtmlMediaCandidates {
    fn push_image_url(&mut self, url: String) {
        if is_webpage_shortlink(&url) {
            return;
        }
        let pl = url_path_lower(&url);
        let ul = url.to_ascii_lowercase();
        if pl.ends_with(".gif") || ul.contains("format=gif") || ul.contains(".gif?") {
            self.gifs.push(url);
        } else if pl.ends_with(".webp") || ul.contains("format=webp") || ul.contains(".webp?") {
            self.webps.push(url);
        } else {
            self.images.push(url);
        }
    }

    fn push_video_url(&mut self, url: String) {
        let pl = url_path_lower(&url);
        let ul = url.to_ascii_lowercase();
        if pl.ends_with(".mp4")
            || pl.ends_with(".webm")
            || pl.ends_with(".gif")
            || pl.ends_with(".gifv")
            || ul.contains("format=mp4")
        {
            self.videos.push(url);
        }
    }

    fn handle_meta_tag(&mut self, tag: &str, base_url: &str) {
        let Some((key, content)) = extract_meta_kv(tag) else {
            return;
        };
        let decoded = decode_html_entities(content);
        if matches!(key.as_str(), "og:type" | "og:image:type" | "twitter:card") {
            let cl = decoded.to_ascii_lowercase();
            self.has_media_og_type |= cl.contains("gif")
                || cl.contains("video")
                || cl.contains("image")
                || cl.contains("photo")
                || cl.contains("player");
        } else if is_og_image(&key) {
            if let Some(url) = resolve_relative_url(base_url, &decoded) {
                self.push_image_url(url);
            }
        } else if is_og_video(&key) {
            if let Some(url) = resolve_relative_url(base_url, &decoded) {
                self.push_video_url(url);
            }
        }
    }

    fn handle_link_tag(&mut self, tag: &str, base_url: &str) {
        let rel = extract_html_attr(tag, "rel").map(|s| s.trim().to_ascii_lowercase());
        if rel.as_deref() != Some("image_src") {
            return;
        }
        let Some(href) = extract_html_attr(tag, "href") else {
            return;
        };
        if let Some(url) = resolve_relative_url(base_url, &decode_html_entities(href)) {
            self.images.push(url);
        }
    }

    fn handle_img_or_source_tag(&mut self, tag: &str, base_url: &str) {
        let Some(src) =
            extract_html_attr(tag, "src").or_else(|| extract_html_attr(tag, "data-src"))
        else {
            return;
        };
        let Some(url) = resolve_relative_url(base_url, &decode_html_entities(src)) else {
            return;
        };
        if is_webpage_shortlink(&url) {
            return;
        }
        let pl = url_path_lower(&url);
        if pl.ends_with(".gif") {
            self.gifs.push(url);
        } else if pl.ends_with(".webp") && looks_like_media_page_url(base_url) {
            self.webps.push(url);
        } else if pl.ends_with(".mp4") || pl.ends_with(".webm") {
            self.videos.push(url);
        }
    }

    fn scan_tag(&mut self, tag: &str, base_url: &str) {
        let lower = tag.to_ascii_lowercase();
        let name = lower.split_whitespace().next().unwrap_or("");
        match name {
            "meta" => self.handle_meta_tag(tag, base_url),
            "link" => self.handle_link_tag(tag, base_url),
            "img" | "video" | "source" => self.handle_img_or_source_tag(tag, base_url),
            _ => {}
        }
    }

    fn pick_animated(&mut self) -> Option<String> {
        if !self.gifs.is_empty() {
            return Some(self.gifs.swap_remove(0));
        }
        if !self.webps.is_empty() {
            return Some(self.webps.swap_remove(0));
        }
        if !self.videos.is_empty() {
            return Some(self.videos.swap_remove(0));
        }
        None
    }

    fn pick_static(self, base_url: &str, explicit_img: bool) -> Option<String> {
        let allow_any =
            explicit_img || self.has_media_og_type || looks_like_media_page_url(base_url);
        self.images
            .into_iter()
            .find(|img| allow_any || (!is_generic_site_logo(img) && looks_like_media_page_url(img)))
    }
}

fn scan_inline_gif_url(scan: &str) -> Option<String> {
    let mut cursor = scan;
    while let Some(pos) = cursor.find("https://") {
        let tail = &cursor[pos..];
        let end = tail
            .find(['"', '\'', '\\', '<', '>', ' ', '\n', '\r'])
            .unwrap_or(tail.len());
        let candidate = decode_html_entities(&tail[..end]);
        if !is_webpage_shortlink(&candidate) && url_path_lower(&candidate).ends_with(".gif") {
            return Some(candidate);
        }
        cursor = &tail[8.min(tail.len())..];
    }
    None
}

fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

pub(super) fn extract_html_media_url(
    html: &str,
    base_url: &str,
    explicit_img: bool,
) -> Option<String> {
    let mut found = HtmlMediaCandidates::default();
    let scan = truncate_utf8(html, 393_216);
    let mut rest = scan;

    while let Some(lt) = rest.find('<') {
        let after_lt = &rest[lt + 1..];
        let Some(gt) = after_lt.find('>') else { break };
        found.scan_tag(after_lt[..gt].trim(), base_url);
        rest = &after_lt[gt + 1..];
    }

    if let Some(anim) = found.pick_animated() {
        return Some(anim);
    }
    if explicit_img || found.has_media_og_type || looks_like_media_page_url(base_url) {
        if let Some(inline_gif) = scan_inline_gif_url(scan) {
            return Some(inline_gif);
        }
    }
    found.pick_static(base_url, explicit_img)
}
