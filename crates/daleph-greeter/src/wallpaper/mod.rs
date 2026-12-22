mod json;
#[cfg(test)]
mod tests;

use crate::background::{is_supported_image, paths_from_target};
use crate::config::resolve_path_str;
use json::write_background_config;
use std::collections::HashSet;
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub const SYSTEM_GREETER_DIR: &str = "/etc/daleph";
pub const SYSTEM_GREETER_CONFIG: &str = "/etc/daleph/greeter.jsonc";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WallpaperUpdate {
    pub configured_path: Option<PathBuf>,
    pub copied_count: usize,
    pub config_path: PathBuf,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WallpaperError {
    PermissionDenied { path: PathBuf, detail: String },
    Message(String),
}

impl fmt::Display for WallpaperError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PermissionDenied { path, detail } => {
                write!(f, "Permission denied for {}: {detail}", path.display())
            }
            Self::Message(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for WallpaperError {}

pub fn apply_wallpaper(
    source: &Path,
    config_path: &Path,
    dest_dir: &Path,
    copy: bool,
) -> Result<WallpaperUpdate, WallpaperError> {
    let resolved = expand_source(source);
    let meta = fs::metadata(&resolved)
        .map_err(|e| map_io_err(&resolved, &e, "Cannot access wallpaper path"))?;
    let (target, copied, warning) = if copy {
        install_target(&resolved, meta.is_dir(), dest_dir)?
    } else {
        reference_target(&resolved, meta.is_dir())?
    };
    let configured = target
        .to_str()
        .ok_or_else(|| WallpaperError::Message("Wallpaper path must be valid UTF-8".into()))?;
    write_background_config(config_path, Some(configured))?;
    Ok(WallpaperUpdate {
        configured_path: Some(target),
        copied_count: copied,
        config_path: config_path.to_path_buf(),
        warning,
    })
}

pub fn clear_wallpaper(
    config_path: &Path,
    dest_dir: &Path,
) -> Result<WallpaperUpdate, WallpaperError> {
    remove_single_siblings(dest_dir, None)?;
    let bg_dir = dest_dir.join("backgrounds");
    if bg_dir.is_dir() {
        remove_stale_images(&bg_dir, &HashSet::new())?;
    }
    write_background_config(config_path, None)?;
    Ok(WallpaperUpdate {
        configured_path: None,
        copied_count: 0,
        config_path: config_path.to_path_buf(),
        warning: None,
    })
}

fn expand_source(source: &Path) -> PathBuf {
    match source.to_str() {
        Some(s) if s == "~" || s.starts_with("~/") => resolve_path_str(s),
        _ => source.to_path_buf(),
    }
}

fn install_target(
    source: &Path,
    is_dir: bool,
    dest_dir: &Path,
) -> Result<(PathBuf, usize, Option<String>), WallpaperError> {
    if is_dir {
        let (dir, count) = install_image_dir(source, dest_dir)?;
        Ok((dir, count, None))
    } else {
        Ok((install_single_image(source, dest_dir)?, 1, None))
    }
}

fn reference_target(
    source: &Path,
    is_dir: bool,
) -> Result<(PathBuf, usize, Option<String>), WallpaperError> {
    if is_dir && paths_from_target(source).is_empty() {
        return Err(WallpaperError::Message(format!(
            "No supported image files found in {}",
            source.display()
        )));
    }
    if !is_dir && !is_supported_image(source) {
        return Err(WallpaperError::Message(format!(
            "Unsupported image file: {}",
            source.display()
        )));
    }
    let canon = fs::canonicalize(source)
        .map_err(|e| map_io_err(source, &e, "Cannot resolve wallpaper path"))?;
    Ok((canon.clone(), 0, readability_warning(&canon)))
}

fn install_single_image(source: &Path, dest_dir: &Path) -> Result<PathBuf, WallpaperError> {
    if !is_supported_image(source) {
        return Err(WallpaperError::Message(format!(
            "Unsupported image file: {}",
            source.display()
        )));
    }
    ensure_dir_mode(dest_dir, 0o755)?;
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "png".into());
    let dest = dest_dir.join(format!("background.{ext}"));
    copy_with_mode(source, &dest, 0o644)?;
    remove_single_siblings(dest_dir, Some(&dest))?;
    Ok(dest)
}

fn install_image_dir(source: &Path, dest_dir: &Path) -> Result<(PathBuf, usize), WallpaperError> {
    let mut images = paths_from_target(source);
    if images.is_empty() {
        return Err(WallpaperError::Message(format!(
            "No supported image files found in {}",
            source.display()
        )));
    }
    images.sort();
    let target_dir = dest_dir.join("backgrounds");
    ensure_dir_mode(&target_dir, 0o755)?;
    let mut keep = HashSet::new();
    for src in &images {
        let Some(name) = src.file_name() else {
            continue;
        };
        copy_with_mode(src, &target_dir.join(name), 0o644)?;
        keep.insert(name.to_os_string());
    }
    remove_stale_images(&target_dir, &keep)?;
    Ok((target_dir, keep.len()))
}

fn copy_with_mode(src: &Path, dest: &Path, mode: u32) -> Result<(), WallpaperError> {
    if !paths_match(src, dest) {
        fs::copy(src, dest).map_err(|e| map_io_err(dest, &e, "Failed copying wallpaper"))?;
    }
    fs::set_permissions(dest, fs::Permissions::from_mode(mode))
        .map_err(|e| map_io_err(dest, &e, "Failed setting permissions"))
}

fn ensure_dir_mode(dir: &Path, mode: u32) -> Result<(), WallpaperError> {
    fs::create_dir_all(dir).map_err(|e| map_io_err(dir, &e, "Failed creating directory"))?;
    fs::set_permissions(dir, fs::Permissions::from_mode(mode))
        .map_err(|e| map_io_err(dir, &e, "Failed setting directory permissions"))
}

fn remove_single_siblings(dest_dir: &Path, keep: Option<&Path>) -> Result<(), WallpaperError> {
    let Ok(entries) = fs::read_dir(dest_dir) else {
        return Ok(());
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let text = name.to_string_lossy();
        let path = entry.path();
        let is_bg = text == "background" || text.starts_with("background.");
        if is_bg
            && !keep.is_some_and(|k| paths_match(&path, k))
            && (path.is_file() || path.is_symlink())
        {
            fs::remove_file(&path)
                .map_err(|e| map_io_err(&path, &e, "Failed removing old wallpaper"))?;
        }
    }
    Ok(())
}

fn remove_stale_images(dir: &Path, keep: &HashSet<OsString>) -> Result<(), WallpaperError> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if !keep.contains(&entry.file_name()) && is_supported_image(&path) {
            fs::remove_file(&path)
                .map_err(|e| map_io_err(&path, &e, "Failed removing old wallpaper"))?;
        }
    }
    Ok(())
}

fn readability_warning(path: &Path) -> Option<String> {
    let in_home = path.starts_with("/home");
    let not_world = fs::metadata(path)
        .ok()
        .is_some_and(|m| m.permissions().mode() & 0o004 == 0);
    (in_home || not_world).then(|| {
        format!(
            "Note: ensure the `greeter` user can read {} (omit --no-copy to install under /etc/daleph).",
            path.display()
        )
    })
}

fn paths_match(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

fn map_io_err(path: &Path, err: &std::io::Error, ctx: &str) -> WallpaperError {
    if err.kind() == ErrorKind::PermissionDenied {
        WallpaperError::PermissionDenied {
            path: path.to_path_buf(),
            detail: err.to_string(),
        }
    } else {
        WallpaperError::Message(format!("{ctx} ({}): {err}", path.display()))
    }
}
