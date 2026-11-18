use super::monitors::detect_monitors;
use super::scan::{resolve_wallpaper_dir, scan_wallpapers, WallpaperItem};
use crate::actions::detach_session;
use crate::{EntryAction, LauncherConfig};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static SEED_COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn pick_random_per_monitor(
    monitors: &[String],
    images: &[WallpaperItem],
    seed: u64,
) -> Vec<(String, PathBuf)> {
    if monitors.is_empty() || images.is_empty() {
        return Vec::new();
    }
    let mut order: Vec<usize> = (0..images.len()).collect();
    shuffle_with_seed(&mut order, seed);
    monitors
        .iter()
        .enumerate()
        .map(|(i, mon)| {
            let img_idx = order[i % order.len()];
            (mon.clone(), images[img_idx].path.clone())
        })
        .collect()
}

fn shuffle_with_seed(slice: &mut [usize], seed: u64) {
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    for i in (1..slice.len()).rev() {
        state = splitmix64_next(state);
        let j = (state as usize) % (i + 1);
        slice.swap(i, j);
    }
}

fn splitmix64_next(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn runtime_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let seq = SEED_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = u64::from(std::process::id());
    nanos ^ seq.rotate_left(17) ^ pid.rotate_left(33)
}

pub fn ensure_awww_ready() -> Result<(), String> {
    if awww_query_ok() {
        return Ok(());
    }
    let mut daemon = Command::new("awww-daemon");
    daemon
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach_session(&mut daemon);
    daemon
        .spawn()
        .map_err(|e| format!("Failed to start awww-daemon: {e}"))?;

    for _ in 0..20 {
        thread::sleep(Duration::from_millis(100));
        if awww_query_ok() {
            return Ok(());
        }
    }
    Err("awww-daemon did not become ready in time".to_string())
}

fn awww_query_ok() -> bool {
    Command::new("awww")
        .arg("query")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn spawn_awww_img(
    path: &Path,
    monitor: Option<&str>,
    transition: &str,
    duration_secs: f32,
) -> Result<(), String> {
    let mut cmd = Command::new("awww");
    cmd.arg("img");
    if let Some(mon) = monitor {
        cmd.args(["-o", mon]);
    }
    let trans = if transition.trim().is_empty() {
        "fade"
    } else {
        transition.trim()
    };
    let dur = format!("{:.2}", duration_secs.max(0.0));
    cmd.arg(path)
        .args(["--transition-type", trans, "--transition-duration", &dur])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach_session(&mut cmd);
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to run awww img: {e}"))
}

pub fn set_wallpaper(
    path: &Path,
    monitor: Option<&str>,
    transition: &str,
    duration_secs: f32,
) -> Result<(), String> {
    ensure_awww_ready()?;
    spawn_awww_img(path, monitor, transition, duration_secs)
}

pub fn set_random_wallpaper(
    dir: &Path,
    monitor: Option<&str>,
    transition: &str,
    duration_secs: f32,
) -> Result<(), String> {
    let items = scan_wallpapers(dir);
    if items.is_empty() {
        return Err(format!("No wallpapers found in {}", dir.display()));
    }
    let idx = (runtime_seed() as usize) % items.len();
    set_wallpaper(&items[idx].path, monitor, transition, duration_secs)
}

pub fn set_random_per_monitor(
    dir: &Path,
    transition: &str,
    duration_secs: f32,
) -> Result<(), String> {
    ensure_awww_ready()?;
    let items = scan_wallpapers(dir);
    if items.is_empty() {
        return Err(format!("No wallpapers found in {}", dir.display()));
    }
    let monitors = detect_monitors();
    if monitors.is_empty() {
        let idx = (runtime_seed() as usize) % items.len();
        return spawn_awww_img(&items[idx].path, None, transition, duration_secs);
    }
    for (mon, path) in pick_random_per_monitor(&monitors, &items, runtime_seed()) {
        spawn_awww_img(&path, Some(&mon), transition, duration_secs)?;
    }
    Ok(())
}

pub fn execute_wallpaper_action(
    action: &EntryAction,
    config: &LauncherConfig,
) -> Result<(), String> {
    let transition = &config.wallpaper_transition_type;
    let dur = config.wallpaper_transition_duration;
    let dir = resolve_wallpaper_dir(&config.wallpaper_dir);
    match action {
        EntryAction::SetWallpaper { path, monitor } => {
            set_wallpaper(path, monitor.as_deref(), transition, dur)
        }
        EntryAction::SetRandomWallpaper { monitor } => {
            set_random_wallpaper(&dir, monitor.as_deref(), transition, dur)
        }
        EntryAction::SetRandomWallpapersPerMonitor => set_random_per_monitor(&dir, transition, dur),
        _ => Ok(()),
    }
}
