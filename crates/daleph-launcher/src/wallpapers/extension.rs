use super::scan::WallpaperItem;
use super::{detect_monitors, resolve_wallpaper_dir, scan_wallpapers, WallpaperTarget};
use crate::fuzzy::fuzzy_score;
use crate::{BuiltinIcon, Entry, EntryAction, EntryIcon, Extension, LauncherConfig};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct WallpaperExtension {
    prefix: String,
    dir: PathBuf,
    items: Vec<WallpaperItem>,
    monitors: Vec<String>,
    target: WallpaperTarget,
}

impl WallpaperExtension {
    pub fn load_from_config(config: &LauncherConfig, load_now: bool) -> Option<Self> {
        if !config.enable_wallpapers {
            return None;
        }
        let dir = resolve_wallpaper_dir(&config.wallpaper_dir);
        let (items, monitors) = if load_now {
            (scan_wallpapers(&dir), detect_monitors())
        } else {
            (Vec::new(), Vec::new())
        };
        Some(Self::new(
            config.wallpaper_prefix.clone(),
            dir,
            items,
            monitors,
        ))
    }

    pub fn new(
        prefix: String,
        dir: PathBuf,
        items: Vec<WallpaperItem>,
        monitors: Vec<String>,
    ) -> Self {
        Self {
            prefix,
            dir,
            items,
            monitors,
            target: WallpaperTarget::AllMonitors,
        }
    }

    pub fn set_data(&mut self, dir: PathBuf, items: Vec<WallpaperItem>, monitors: Vec<String>) {
        self.dir = dir;
        self.items = items;
        self.monitors = monitors;
        if let WallpaperTarget::Monitor(ref active) = self.target {
            if !self.monitors.iter().any(|m| m == active) {
                self.target = WallpaperTarget::AllMonitors;
            }
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn monitors(&self) -> &[String] {
        &self.monitors
    }

    pub fn target(&self) -> &WallpaperTarget {
        &self.target
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn cycle_target(&mut self) {
        if self.monitors.is_empty() {
            self.target = WallpaperTarget::AllMonitors;
            return;
        }
        self.target = match &self.target {
            WallpaperTarget::AllMonitors => WallpaperTarget::Monitor(self.monitors[0].clone()),
            WallpaperTarget::Monitor(curr) => self
                .monitors
                .iter()
                .position(|m| m == curr)
                .and_then(|idx| self.monitors.get(idx + 1))
                .map_or(WallpaperTarget::AllMonitors, |next| {
                    WallpaperTarget::Monitor(next.clone())
                }),
        };
    }

    fn target_monitor_opt(&self) -> Option<String> {
        match &self.target {
            WallpaperTarget::AllMonitors => None,
            WallpaperTarget::Monitor(m) => Some(m.clone()),
        }
    }

    fn target_description(&self) -> String {
        match &self.target {
            WallpaperTarget::AllMonitors => "All monitors".to_string(),
            WallpaperTarget::Monitor(m) => format!("Monitor {m}"),
        }
    }

    fn build_random_entries(&self, trimmed: &str) -> Vec<Entry> {
        if self.items.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        if let Some(entry) = self.random_per_monitor_entry(trimmed) {
            out.push(entry);
        }
        if let Some(entry) = self.random_single_monitor_entry(trimmed) {
            out.push(entry);
        }
        out
    }

    fn random_per_monitor_entry(&self, trimmed: &str) -> Option<Entry> {
        let title = "Random Wallpaper per Monitor".to_string();
        let score = if trimmed.is_empty() {
            1_000_000
        } else {
            fuzzy_score(trimmed, "random wallpaper per monitor shuffle all")? + 1000
        };
        let sub = if self.monitors.is_empty() {
            "Pick a distinct random wallpaper for each monitor".to_string()
        } else {
            format!(
                "Shuffle distinct wallpapers across {} monitors ({})",
                self.monitors.len(),
                self.monitors.join(", ")
            )
        };
        Some(Entry {
            id: "wp:random-per-monitor".to_string(),
            title,
            subtitle: Some(sub),
            badge: Some("Random".to_string()),
            icon: EntryIcon::Builtin(BuiltinIcon::Shuffle),
            score,
            action: EntryAction::SetRandomWallpapersPerMonitor,
        })
    }

    fn random_single_monitor_entry(&self, trimmed: &str) -> Option<Entry> {
        let WallpaperTarget::Monitor(ref mon) = self.target else {
            return None;
        };
        let title = format!("Random Wallpaper on {mon}");
        let score = if trimmed.is_empty() {
            999_500
        } else {
            fuzzy_score(trimmed, &format!("{title} shuffle"))? + 950
        };
        Some(Entry {
            id: format!("wp:random-{mon}"),
            title,
            subtitle: Some(format!(
                "Pick a random wallpaper from {} for {mon}",
                self.dir.display()
            )),
            badge: Some("Random".to_string()),
            icon: EntryIcon::Builtin(BuiltinIcon::Shuffle),
            score,
            action: EntryAction::SetRandomWallpaper {
                monitor: Some(mon.clone()),
            },
        })
    }

    fn entry_subtitle(&self, item: &WallpaperItem) -> String {
        let file = item
            .path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&item.name);
        format!("{}  ·  {file}", self.target_description())
    }

    fn build_wallpaper_entry(
        &self,
        idx: usize,
        item: &WallpaperItem,
        trimmed: &str,
    ) -> Option<Entry> {
        let score = score_wallpaper(idx, &item.name, trimmed)?;
        let (key, path) = (item.thumb_key.clone(), item.path.clone());
        Some(Entry {
            id: key.clone(),
            title: item.name.clone(),
            subtitle: Some(self.entry_subtitle(item)),
            badge: Some(item.ext_badge.clone()),
            icon: EntryIcon::WallpaperThumb {
                thumb_key: key,
                path: path.clone(),
            },
            score,
            action: EntryAction::SetWallpaper {
                path,
                monitor: self.target_monitor_opt(),
            },
        })
    }
}

fn score_wallpaper(idx: usize, name: &str, trimmed: &str) -> Option<i32> {
    if trimmed.is_empty() {
        Some(500_000_i32.saturating_sub(idx as i32))
    } else {
        fuzzy_score(trimmed, name)
    }
}

impl Extension for WallpaperExtension {
    fn id(&self) -> &str {
        "wallpapers"
    }

    fn name(&self) -> &str {
        "Wallpapers"
    }

    fn prefix(&self) -> Option<&str> {
        Some(&self.prefix)
    }

    fn query(&self, query: &str, explicit: bool) -> Vec<Entry> {
        if !explicit {
            return Vec::new();
        }
        let trimmed = query.trim();
        let mut results = self.build_random_entries(trimmed);
        for (idx, item) in self.items.iter().enumerate() {
            if let Some(entry) = self.build_wallpaper_entry(idx, item, trimmed) {
                results.push(entry);
            }
        }
        results.sort_by_key(|e| std::cmp::Reverse(e.score));
        results
    }
}
