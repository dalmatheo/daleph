use image::DynamicImage;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SUPPORTED_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WallpaperItem {
    pub name: String,
    pub path: PathBuf,
    pub ext_badge: String,
    pub thumb_key: String,
}

pub fn resolve_wallpaper_dir(configured: &str) -> PathBuf {
    let trimmed = configured.trim();
    if trimmed.is_empty() {
        return default_wallpaper_dir();
    }
    if let Some(rest) = trimmed.strip_prefix("~/") {
        return home_or_dot().join(rest);
    }
    if trimmed == "~" {
        return home_or_dot();
    }
    PathBuf::from(trimmed)
}

fn default_wallpaper_dir() -> PathBuf {
    home_or_dot().join("Pictures").join("Wallpapers")
}

fn home_or_dot() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

pub fn is_supported_wallpaper(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    SUPPORTED_EXTS
        .iter()
        .any(|cand| ext.eq_ignore_ascii_case(cand))
}

pub fn scan_wallpapers(dir: &Path) -> Vec<WallpaperItem> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items: Vec<WallpaperItem> = entries
        .filter_map(|res| res.ok())
        .map(|entry| entry.path())
        .filter(|path| is_regular_target(path) && is_supported_wallpaper(path))
        .map(build_wallpaper_item)
        .collect();

    items.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    items
}

fn is_regular_target(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_file())
}

fn build_wallpaper_item(path: PathBuf) -> WallpaperItem {
    let name = path
        .file_stem()
        .or_else(|| path.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("wallpaper")
        .to_string();
    let ext_badge = path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_uppercase)
        .unwrap_or_else(|| "IMG".to_string());
    let thumb_key = format!("wp:{}", path.to_string_lossy());
    WallpaperItem {
        name,
        path,
        ext_badge,
        thumb_key,
    }
}

pub fn decode_wallpaper_thumbnail(
    path: &Path,
    max_w: u32,
    max_h: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::open(path)
        .ok()
        .or_else(|| decode_via_external_tool(path))?;
    Some(thumbnail_rgba(img, max_w, max_h))
}

fn thumbnail_rgba(img: DynamicImage, max_w: u32, max_h: u32) -> (u32, u32, Vec<u8>) {
    let thumb = img.thumbnail(max_w.max(16), max_h.max(16));
    let rgba = thumb.to_rgba8();
    let (w, h) = rgba.dimensions();
    (w, h, rgba.into_raw())
}

fn decode_via_external_tool(path: &Path) -> Option<DynamicImage> {
    let path_str = path.to_str()?;
    decode_with_ffmpeg(path_str).or_else(|| decode_with_magick(path_str))
}

fn decode_with_ffmpeg(path_str: &str) -> Option<DynamicImage> {
    let out = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-y",
            "-i",
            path_str,
            "-vframes",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| image::load_from_memory(&out.stdout).ok())
        .flatten()
}

fn decode_with_magick(path_str: &str) -> Option<DynamicImage> {
    let frame_arg = format!("{path_str}[0]");
    let out = Command::new("magick")
        .args([&frame_arg, "png:-"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| image::load_from_memory(&out.stdout).ok())
        .flatten()
}
