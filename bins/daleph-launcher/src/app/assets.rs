use super::messages::Message;
use super::state::{App, CachedIcon, ThumbJob};
use super::MAX_CONCURRENT_THUMB_DECODES;
use daleph_launcher_core::{apps, clipboard, wallpapers, EntryIcon};
use iced::widget::{image, svg};
use iced::Task;
use std::path::PathBuf;

pub(super) fn spawn_refresh_rate() -> Task<Message> {
    Task::perform(
        async {
            tokio::task::spawn_blocking(daleph_hyprland::get_focused_monitor_refresh_rate)
                .await
                .unwrap_or(144.0)
        },
        Message::RefreshRateLoaded,
    )
}

pub(super) fn spawn_clipboard_load() -> Task<Message> {
    Task::perform(
        async {
            tokio::task::spawn_blocking(clipboard::load_entries)
                .await
                .unwrap_or_default()
        },
        Message::ClipboardLoaded,
    )
}

pub(super) fn spawn_wallpaper_load(dir: PathBuf) -> Task<Message> {
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                (
                    wallpapers::scan_wallpapers(&dir),
                    wallpapers::detect_monitors(),
                )
            })
            .await
            .unwrap_or_default()
        },
        |(items, monitors)| Message::WallpapersLoaded(items, monitors),
    )
}

pub(super) fn spawn_app_scan() -> Task<Message> {
    Task::perform(
        async {
            tokio::task::spawn_blocking(apps::scan_desktop_apps)
                .await
                .unwrap_or_default()
        },
        Message::AppsRefreshed,
    )
}

fn spawn_icon_lookup(missing_icons: Vec<String>) -> Task<Message> {
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                missing_icons
                    .into_iter()
                    .map(|name| {
                        let path = apps::resolve_icon_name(&name);
                        (name, path)
                    })
                    .collect()
            })
            .await
            .unwrap_or_default()
        },
        Message::IconsResolved,
    )
}

fn spawn_thumb_decode(job: ThumbJob) -> Task<Message> {
    Task::perform(
        async move {
            let id = job.key().to_string();
            let decoded = tokio::task::spawn_blocking(move || match job {
                ThumbJob::Clip { raw_line, .. } => {
                    clipboard::decode_image_thumbnail(&raw_line, 176, 108)
                }
                ThumbJob::Wallpaper { path, .. } => {
                    wallpapers::decode_wallpaper_thumbnail(&path, 176, 108)
                }
            })
            .await
            .ok()
            .flatten();
            (id, decoded)
        },
        |(id, res)| Message::ThumbLoaded(id, res),
    )
}

fn icon_from_path(path: PathBuf) -> CachedIcon {
    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    if is_svg {
        CachedIcon::Vector(svg::Handle::from_path(path))
    } else {
        CachedIcon::Raster(image::Handle::from_path(path))
    }
}

impl App {
    fn collect_missing_assets(&mut self) -> Vec<String> {
        let mut missing_icons = Vec::new();
        let mut queued_images = 0usize;
        for idx in 0..self.rows.len() {
            let icon = self.rows[idx].entry.icon.clone();
            self.collect_row_asset(&icon, &mut missing_icons, &mut queued_images);
        }
        missing_icons
    }

    fn collect_row_asset(
        &mut self,
        icon: &EntryIcon,
        missing_icons: &mut Vec<String>,
        queued_images: &mut usize,
    ) {
        if let EntryIcon::IconName(name) = icon {
            if !self.assets.icons.contains_key(name)
                && self.assets.icon_in_flight.insert(name.clone())
            {
                missing_icons.push(name.clone());
            }
            return;
        }
        if *queued_images < 32 {
            if let Some((key, job)) = thumb_job_for(icon) {
                self.enqueue_thumb(key, queued_images, job);
            }
        }
    }

    fn enqueue_thumb(&mut self, key: &str, count: &mut usize, job: ThumbJob) {
        if !self.assets.thumbs.contains_key(key) && !self.assets.thumb_queued_ids.contains(key) {
            *count += 1;
            self.assets.thumb_queued_ids.insert(key.to_string());
            self.assets.thumb_queue.push_back(job);
        }
    }

    pub(super) fn prepare_visible_assets(&mut self) -> Task<Message> {
        let missing_icons = self.collect_missing_assets();
        let mut tasks = Vec::new();
        if !missing_icons.is_empty() {
            tasks.push(spawn_icon_lookup(missing_icons));
        }
        tasks.push(self.pump_thumb_queue());
        Task::batch(tasks)
    }

    pub(super) fn pump_thumb_queue(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        while self.assets.thumbs_in_flight < MAX_CONCURRENT_THUMB_DECODES {
            let Some(job) = self.assets.thumb_queue.pop_front() else {
                break;
            };
            self.assets.thumbs_in_flight += 1;
            tasks.push(spawn_thumb_decode(job));
        }
        if tasks.is_empty() {
            Task::none()
        } else {
            Task::batch(tasks)
        }
    }

    pub(super) fn apply_resolved_icons(&mut self, resolved: Vec<(String, Option<PathBuf>)>) {
        for (name, path) in resolved {
            self.assets.icon_in_flight.remove(&name);
            self.assets.icons.insert(name, path.map(icon_from_path));
        }
    }

    pub(super) fn apply_thumb(
        &mut self,
        id: String,
        decoded: Option<(u32, u32, Vec<u8>)>,
    ) -> Task<Message> {
        self.assets.thumbs_in_flight = self.assets.thumbs_in_flight.saturating_sub(1);
        self.assets.thumb_queued_ids.remove(&id);
        let handle = decoded.map(|(w, h, rgba)| image::Handle::from_rgba(w, h, rgba));
        self.assets.thumbs.insert(id, handle);
        self.pump_thumb_queue()
    }
}

fn thumb_job_for(icon: &EntryIcon) -> Option<(&str, ThumbJob)> {
    match icon {
        EntryIcon::ClipImage { clip_id, raw_line } => Some((
            clip_id.as_str(),
            ThumbJob::Clip {
                key: clip_id.clone(),
                raw_line: raw_line.clone(),
            },
        )),
        EntryIcon::WallpaperThumb { thumb_key, path } => Some((
            thumb_key.as_str(),
            ThumbJob::Wallpaper {
                key: thumb_key.clone(),
                path: path.clone(),
            },
        )),
        _ => None,
    }
}
