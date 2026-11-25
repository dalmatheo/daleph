use super::assets::{spawn_clipboard_load, spawn_wallpaper_load};
use super::messages::Message;
use super::state::App;
use super::stream::trim_memory;
use crate::ipc::IpcCommand;
use daleph_launcher_core::{ClipItem, DesktopApp, EntryAction, LauncherMode, WallpaperItem};
use iced::widget::{scrollable, text_input};
use iced::Task;
use std::path::PathBuf;
use std::time::Instant;

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::QueryChanged(q) => self.handle_query_changed(q),
            Message::ClearQuery => self.handle_clear_query(),
            Message::SelectMode(mode) => self.handle_select_mode(mode),
            Message::SelectModeIndex(idx) => self.handle_select_mode_index(idx),
            Message::CycleMode(reverse) => self.handle_cycle_mode(reverse),
            Message::CycleWallpaperTarget => self.handle_cycle_wallpaper_target(),
            Message::MoveSelection(delta) => self.handle_move_selection(delta),
            Message::ActivateSelected => self.activate(self.selected),
            Message::ActivateIndex(idx) => self.activate(idx),
            Message::DeleteSelectedClip => self.handle_delete_selected_clip(),
            Message::WipeClipboard => self.handle_wipe_clipboard(),
            Message::ClipboardLoaded(items) => self.handle_clipboard_loaded(items),
            Message::WallpapersLoaded(items, mons) => self.handle_wallpapers_loaded(items, mons),
            Message::AppsRefreshed(apps_list) => self.handle_apps_refreshed(apps_list),
            Message::IconsResolved(resolved) => self.handle_icons_resolved(resolved),
            Message::ThumbLoaded(id, data) => self.apply_thumb(id, data),
            Message::RefreshRateLoaded(hz) => self.handle_refresh_rate(hz),
            Message::ScrollFrame(now) => self.handle_scroll_frame(now),
            Message::FocusSearch => self.handle_focus_search(),
            Message::Ipc(cmd) => self.handle_ipc(cmd),
            Message::TrimMemory => self.handle_trim_memory(),
            Message::Close => self.close_window(),
            _ => Task::none(),
        }
    }

    fn handle_query_changed(&mut self, query: String) -> Task<Message> {
        self.query = query;
        self.error = None;
        self.refresh_results()
    }

    fn handle_clear_query(&mut self) -> Task<Message> {
        self.query.clear();
        self.error = None;
        let refresh = self.refresh_results();
        Task::batch([text_input::focus(self.search_id.clone()), refresh])
    }

    fn handle_select_mode(&mut self, mode: LauncherMode) -> Task<Message> {
        if self.mode == mode {
            return text_input::focus(self.search_id.clone());
        }
        self.mode = mode;
        self.error = None;
        let refresh = self.refresh_results();
        let mut tasks = vec![text_input::focus(self.search_id.clone()), refresh];
        if mode == LauncherMode::Clipboard {
            tasks.push(spawn_clipboard_load());
        } else if mode == LauncherMode::Wallpapers {
            if let Some(wp) = &self.engine.wallpapers {
                tasks.push(spawn_wallpaper_load(wp.dir().to_path_buf()));
            }
        }
        Task::batch(tasks)
    }

    fn handle_cycle_wallpaper_target(&mut self) -> Task<Message> {
        if self.mode != LauncherMode::Wallpapers {
            return Task::none();
        }
        self.engine.cycle_wallpaper_target();
        self.refresh_preserving_selection()
    }

    fn handle_select_mode_index(&mut self, idx: usize) -> Task<Message> {
        match self.available_modes.get(idx).copied() {
            Some(mode) => self.handle_select_mode(mode),
            None => Task::none(),
        }
    }

    fn handle_cycle_mode(&mut self, reverse: bool) -> Task<Message> {
        let Some(pos) = self.available_modes.iter().position(|m| *m == self.mode) else {
            return Task::none();
        };
        let len = self.available_modes.len();
        let next = if reverse {
            if pos == 0 {
                len - 1
            } else {
                pos - 1
            }
        } else {
            (pos + 1) % len
        };
        let mode = self.available_modes[next];
        self.handle_select_mode(mode)
    }

    fn handle_move_selection(&mut self, delta: isize) -> Task<Message> {
        if self.rows.is_empty() {
            return Task::none();
        }
        let len = self.rows.len() as isize;
        self.selected = (self.selected as isize + delta).rem_euclid(len) as usize;
        self.schedule_smooth_scroll_to_selected();
        Task::none()
    }

    fn handle_icons_resolved(&mut self, resolved: Vec<(String, Option<PathBuf>)>) -> Task<Message> {
        self.apply_resolved_icons(resolved);
        Task::none()
    }

    fn handle_clipboard_loaded(&mut self, items: Vec<ClipItem>) -> Task<Message> {
        self.engine.set_clipboard_items(items);
        let clip_prefix = self.engine.config.clipboard_prefix.as_str();
        let viewing_clip = self.mode == LauncherMode::Clipboard
            || self.query.trim_start().starts_with(clip_prefix);
        if self.visible && viewing_clip {
            return self.refresh_preserving_selection();
        }
        Task::none()
    }

    fn handle_wallpapers_loaded(
        &mut self,
        items: Vec<WallpaperItem>,
        monitors: Vec<String>,
    ) -> Task<Message> {
        if let Some(wp) = &mut self.engine.wallpapers {
            let dir = wp.dir().to_path_buf();
            self.engine.set_wallpaper_data(dir, items, monitors);
        }
        let wp_prefix = self.engine.config.wallpaper_prefix.as_str();
        let viewing_wp =
            self.mode == LauncherMode::Wallpapers || self.query.trim_start().starts_with(wp_prefix);
        if self.visible && viewing_wp {
            return self.refresh_preserving_selection();
        }
        Task::none()
    }

    fn handle_apps_refreshed(&mut self, apps_list: Vec<DesktopApp>) -> Task<Message> {
        self.engine.apps.set_apps(apps_list);
        if self.visible && matches!(self.mode, LauncherMode::All | LauncherMode::Apps) {
            return self.refresh_preserving_selection();
        }
        Task::none()
    }

    fn handle_scroll_frame(&mut self, now: Instant) -> Task<Message> {
        let Some(y) = self.scroll.advance(now) else {
            self.scroll.last_frame = None;
            return Task::none();
        };
        scrollable::scroll_to(
            self.list_id.clone(),
            scrollable::AbsoluteOffset { x: 0.0, y },
        )
    }

    fn handle_delete_selected_clip(&mut self) -> Task<Message> {
        let Some(row) = self.rows.get(self.selected) else {
            return Task::none();
        };
        let EntryAction::CliphistCopy(raw_line) = &row.entry.action else {
            return Task::none();
        };
        let raw = raw_line.clone();
        match self.engine.delete_clipboard_entry(&raw) {
            Ok(()) => self.refresh_preserving_selection(),
            Err(err) => {
                self.error = Some(err);
                Task::none()
            }
        }
    }

    fn handle_wipe_clipboard(&mut self) -> Task<Message> {
        match self.engine.wipe_clipboard() {
            Ok(()) => {
                self.assets.clear_thumbnails(false);
                self.refresh_results()
            }
            Err(err) => {
                self.error = Some(err);
                Task::none()
            }
        }
    }

    fn handle_refresh_rate(&mut self, hz: f32) -> Task<Message> {
        self.scroll.frame_dt = 1.0 / hz.clamp(30.0, 360.0);
        Task::none()
    }

    fn handle_focus_search(&self) -> Task<Message> {
        if self.visible {
            text_input::focus(self.search_id.clone())
        } else {
            Task::none()
        }
    }

    fn handle_ipc(&mut self, cmd: IpcCommand) -> Task<Message> {
        match cmd {
            IpcCommand::Quit => Self::exit_clean(),
            IpcCommand::Toggle(req_mode) => {
                if !self.visible {
                    self.open_window(req_mode)
                } else if req_mode == self.mode || req_mode == LauncherMode::All {
                    self.close_window()
                } else {
                    self.handle_select_mode(req_mode)
                }
            }
        }
    }

    fn handle_trim_memory(&self) -> Task<Message> {
        trim_memory();
        Task::none()
    }

    fn activate(&mut self, idx: usize) -> Task<Message> {
        let Some(row) = self.rows.get(idx) else {
            return Task::none();
        };
        let action = row.entry.action.clone();
        match self.engine.execute(&action) {
            Ok(()) => self.close_window(),
            Err(err) => {
                self.error = Some(err);
                Task::none()
            }
        }
    }
}
