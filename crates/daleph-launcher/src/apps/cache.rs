use super::desktop::{scan_desktop_apps_in, xdg_app_dirs, DesktopApp};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const APPS_CACHE_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct DirStamp {
    pub(super) path: PathBuf,
    pub(super) secs: u64,
    pub(super) nanos: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct AppsDiskCache {
    version: u32,
    dirs: Vec<DirStamp>,
    apps: Vec<DesktopApp>,
}

fn apps_cache_path() -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join("daleph").join("apps-cache.json"))
}

fn dir_stamps(dirs: &[PathBuf]) -> Vec<DirStamp> {
    dirs.iter()
        .filter_map(|dir| {
            let meta = fs::metadata(dir).ok()?;
            let dur = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
            Some(DirStamp {
                path: dir.clone(),
                secs: dur.as_secs(),
                nanos: dur.subsec_nanos(),
            })
        })
        .collect()
}

pub(super) fn read_apps_cache(path: &Path, expected_dirs: &[DirStamp]) -> Option<Vec<DesktopApp>> {
    let raw = fs::read(path).ok()?;
    let cache: AppsDiskCache = serde_json::from_slice(&raw).ok()?;
    if cache.version == APPS_CACHE_VERSION && cache.dirs == expected_dirs {
        Some(cache.apps)
    } else {
        None
    }
}

pub(super) fn write_apps_cache(path: &Path, dirs: Vec<DirStamp>, apps: &[DesktopApp]) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let cache = AppsDiskCache {
        version: APPS_CACHE_VERSION,
        dirs,
        apps: apps.to_vec(),
    };
    if let Ok(bytes) = serde_json::to_vec(&cache) {
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }
}

pub fn load_cached_desktop_apps() -> Vec<DesktopApp> {
    let dirs = xdg_app_dirs();
    let stamps = dir_stamps(&dirs);
    if let Some(cache_path) = apps_cache_path() {
        if let Some(cached) = read_apps_cache(&cache_path, &stamps) {
            return cached;
        }
        let apps = scan_desktop_apps_in(&dirs);
        write_apps_cache(&cache_path, stamps, &apps);
        return apps;
    }
    scan_desktop_apps_in(&dirs)
}

pub fn scan_desktop_apps() -> Vec<DesktopApp> {
    let dirs = xdg_app_dirs();
    let stamps = dir_stamps(&dirs);
    let apps = scan_desktop_apps_in(&dirs);
    if let Some(cache_path) = apps_cache_path() {
        write_apps_cache(&cache_path, stamps, &apps);
    }
    apps
}
