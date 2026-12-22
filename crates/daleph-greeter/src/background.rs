use crate::config::resolve_path_str;
use image::DynamicImage;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "bmp"];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BackgroundPlan {
    pub paths: Vec<PathBuf>,
    pub current: usize,
}

impl BackgroundPlan {
    pub fn discover(cli_bg: Option<&Path>, configured: Option<&str>) -> Self {
        let mut paths = discover_paths(cli_bg, configured);
        if paths.is_empty() {
            return Self::default();
        }
        paths.sort();
        Self { paths, current: 0 }
    }

    pub fn current_path(&self) -> Option<&PathBuf> {
        self.paths.get(self.current)
    }

    pub fn has_multiple(&self) -> bool {
        self.paths.len() > 1
    }

    pub fn cycle_next(&mut self) -> Option<&PathBuf> {
        if self.paths.is_empty() {
            return None;
        }
        self.current = (self.current + 1) % self.paths.len();
        self.current_path()
    }
}

fn discover_paths(cli_bg: Option<&Path>, configured: Option<&str>) -> Vec<PathBuf> {
    if let Some(p) = cli_bg {
        return paths_from_target(p);
    }
    if let Some(raw) = configured.map(str::trim).filter(|s| !s.is_empty()) {
        return paths_from_target(&resolve_path_str(raw));
    }
    default_system_backgrounds()
}

fn default_system_backgrounds() -> Vec<PathBuf> {
    let dir = Path::new("/etc/daleph/backgrounds");
    if dir.is_dir() {
        let found = scan_image_dir(dir);
        if !found.is_empty() {
            return found;
        }
    }
    let candidates = [
        "/etc/daleph/background",
        "/etc/daleph/background.png",
        "/etc/daleph/background.jpg",
        "/etc/daleph/background.jpeg",
        "/etc/daleph/background.webp",
        "/etc/daleph/background.gif",
        "/etc/daleph/background.bmp",
    ];
    candidates
        .iter()
        .map(Path::new)
        .find(|p| fs::metadata(p).is_ok_and(|m| m.is_file()))
        .map(|p| vec![p.to_path_buf()])
        .unwrap_or_default()
}

pub(crate) fn paths_from_target(target: &Path) -> Vec<PathBuf> {
    if fs::metadata(target).is_ok_and(|m| m.is_dir()) {
        scan_image_dir(target)
    } else if fs::metadata(target).is_ok_and(|m| m.is_file()) {
        vec![target.to_path_buf()]
    } else {
        Vec::new()
    }
}

fn scan_image_dir(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| is_supported_image(p))
        .collect()
}

pub fn is_supported_image(path: &Path) -> bool {
    if !fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return false;
    }
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| IMAGE_EXTS.iter().any(|cand| ext.eq_ignore_ascii_case(cand)))
}

pub fn decode_background_rgba(path: &Path, max_w: u32, max_h: u32) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::open(path)
        .ok()
        .or_else(|| decode_via_external_tool(path))?;
    let resized = img.thumbnail(max_w.max(320), max_h.max(200));
    let rgba = resized.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some((w, h, rgba.into_raw()))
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
