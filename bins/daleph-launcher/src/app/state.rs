use super::messages::Message;
use super::scroll::ScrollState;
use super::theme::{scale, ThemeState};
use super::{BASE_IMAGE_ROW_HEIGHT, BASE_ROW_GAP, BASE_ROW_HEIGHT, BASE_VIEWPORT_HEIGHT};
use daleph_launcher_core::{Entry, EntryIcon, LauncherEngine, LauncherMode};
use iced::widget::{image, scrollable, svg, text_input};
use iced::Task;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Clone)]
pub(super) enum CachedIcon {
    Raster(image::Handle),
    Vector(svg::Handle),
}

#[derive(Clone)]
pub(super) enum ThumbJob {
    Clip { key: String, raw_line: String },
    Wallpaper { key: String, path: PathBuf },
}

impl ThumbJob {
    pub(super) fn key(&self) -> &str {
        match self {
            Self::Clip { key, .. } | Self::Wallpaper { key, .. } => key,
        }
    }
}

pub(super) struct DisplayRow {
    pub entry: Entry,
    pub title_display: String,
    pub title_ascii: bool,
    pub subtitle_display: Option<String>,
    pub subtitle_ascii: bool,
    pub has_thumbnail: bool,
}

impl DisplayRow {
    pub(super) fn from_entry(entry: Entry) -> Self {
        let has_thumbnail = matches!(
            entry.icon,
            EntryIcon::ClipImage { .. } | EntryIcon::WallpaperThumb { .. }
        );
        let title_display = truncate_single_line(&entry.title, if has_thumbnail { 46 } else { 60 });
        let title_ascii = title_display.is_ascii();
        let subtitle_display = entry
            .subtitle
            .as_deref()
            .map(|s| truncate_single_line(s, if has_thumbnail { 56 } else { 72 }));
        let subtitle_ascii = subtitle_display.as_deref().is_none_or(str::is_ascii);
        Self {
            entry,
            title_display,
            title_ascii,
            subtitle_display,
            subtitle_ascii,
            has_thumbnail,
        }
    }
}

#[derive(Default)]
pub(super) struct AssetCache {
    pub icons: HashMap<String, Option<CachedIcon>>,
    pub icon_in_flight: HashSet<String>,
    pub thumbs: HashMap<String, Option<image::Handle>>,
    pub thumb_queue: VecDeque<ThumbJob>,
    pub thumb_queued_ids: HashSet<String>,
    pub thumbs_in_flight: usize,
}

impl AssetCache {
    pub(super) fn clear_thumbnails(&mut self, shrink: bool) {
        self.thumbs.clear();
        self.thumb_queue.clear();
        self.thumb_queued_ids.clear();
        if shrink {
            self.thumbs.shrink_to_fit();
            self.thumb_queue.shrink_to_fit();
            self.thumb_queued_ids.shrink_to_fit();
        }
    }
}

pub struct App {
    pub(super) theme_state: ThemeState,
    pub(super) engine: LauncherEngine,
    pub(super) available_modes: Vec<LauncherMode>,
    pub(super) mode: LauncherMode,
    pub(super) query: String,
    pub(super) rows: Vec<DisplayRow>,
    pub(super) selected: usize,
    pub(super) search_id: text_input::Id,
    pub(super) list_id: scrollable::Id,
    pub(super) window_id: Option<iced::window::Id>,
    pub(super) visible: bool,
    pub(super) stay_resident: bool,
    pub(super) last_app_scan: Instant,
    pub(super) assets: AssetCache,
    pub(super) scroll: ScrollState,
    pub(super) error: Option<String>,
}

pub(super) fn compute_available_modes(engine: &LauncherEngine) -> Vec<LauncherMode> {
    let mut modes = vec![LauncherMode::All];
    if engine.calc.is_some() {
        modes.push(LauncherMode::Calc);
    }
    if engine.clipboard.is_some() {
        modes.push(LauncherMode::Clipboard);
    }
    if engine.web.is_some() {
        modes.push(LauncherMode::Web);
    }
    if engine.wallpapers.is_some() {
        modes.push(LauncherMode::Wallpapers);
    }
    for i in 0..engine.custom.len() {
        modes.push(LauncherMode::Custom(i));
    }
    modes
}

pub(super) fn truncate_single_line(raw: &str, max_chars: usize) -> String {
    let single: String = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if single.chars().count() <= max_chars {
        single
    } else {
        let cut: String = single.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{cut}…")
    }
}

impl App {
    pub(super) fn row_height_for(has_thumbnail: bool, sc: f32) -> f32 {
        let base = if has_thumbnail {
            BASE_IMAGE_ROW_HEIGHT
        } else {
            BASE_ROW_HEIGHT
        };
        (base * sc).round()
    }

    pub(super) fn selected_bounds(&self) -> (f32, f32) {
        let sc = scale(&self.theme_state.theme);
        let gap = (BASE_ROW_GAP * sc).round();
        let mut y = 0.0f32;
        for (i, row) in self.rows.iter().enumerate() {
            let h = Self::row_height_for(row.has_thumbnail, sc);
            if i == self.selected {
                return (y, y + h);
            }
            y += h + gap;
        }
        (0.0, 0.0)
    }

    pub(super) fn schedule_smooth_scroll_to_selected(&mut self) {
        let sc = scale(&self.theme_state.theme);
        let viewport_h = (BASE_VIEWPORT_HEIGHT * sc).round();
        let (top, bottom) = self.selected_bounds();
        let current = self.scroll.target_y.unwrap_or(self.scroll.y);

        let target = if top < current {
            top
        } else if bottom > current + viewport_h {
            (bottom - viewport_h).max(0.0)
        } else {
            return;
        };

        self.scroll.target_y = Some(target.max(0.0));
    }

    pub(super) fn query_rows(&self, mode: LauncherMode, query: &str) -> Vec<DisplayRow> {
        self.engine
            .query(mode, query)
            .into_iter()
            .map(DisplayRow::from_entry)
            .collect()
    }

    pub(super) fn refresh_results(&mut self) -> Task<Message> {
        self.rows = self.query_rows(self.mode, &self.query);
        self.selected = 0;
        self.scroll.reset();
        let assets = self.prepare_visible_assets();
        let top = scrollable::scroll_to(
            self.list_id.clone(),
            scrollable::AbsoluteOffset { x: 0.0, y: 0.0 },
        );
        Task::batch([assets, top])
    }

    pub(super) fn refresh_preserving_selection(&mut self) -> Task<Message> {
        let prev = self.selected;
        self.rows = self.query_rows(self.mode, &self.query);
        self.selected = if self.rows.is_empty() {
            0
        } else {
            prev.min(self.rows.len() - 1)
        };
        self.prepare_visible_assets()
    }
}
