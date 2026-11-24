use super::assets::{
    spawn_app_scan, spawn_clipboard_load, spawn_refresh_rate, spawn_wallpaper_load,
};
use super::messages::Message;
use super::scroll::ScrollState;
use super::state::{compute_available_modes, App, AssetCache};
use super::stream::{ipc_command_stream, sleep_ms};
use super::theme::ThemeState;
use super::window_size;
use crate::ipc;
use daleph_launcher_core::{LauncherConfig, LauncherEngine, LauncherMode};
use daleph_theme::ThemeConfig;
use iced::widget::{scrollable, text_input};
use iced::{Color, Subscription, Task};
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn new_layer_shell_task(id: iced::window::Id, size: (u32, u32)) -> Task<Message> {
    Task::done(Message::NewLayerShell {
        settings: NewLayerShellSettings {
            size: Some(size),
            layer: Layer::Overlay,
            anchor: Anchor::empty(),
            exclusive_zone: Some(-1),
            margin: None,
            keyboard_interactivity: KeyboardInteractivity::Exclusive,
            use_last_output: false,
            events_transparent: false,
        },
        id,
    })
}

fn on_unfocus(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    if let iced::Event::Window(iced::window::Event::Unfocused) = event {
        Some(Message::Close)
    } else {
        None
    }
}

impl App {
    fn build_initial_state(
        theme: ThemeConfig,
        theme_path: Option<PathBuf>,
        engine: LauncherEngine,
        initial_mode: LauncherMode,
        visible: bool,
        stay_resident: bool,
    ) -> Self {
        let available_modes = compute_available_modes(&engine);
        Self {
            theme_state: ThemeState::new(theme, theme_path),
            engine,
            available_modes,
            mode: initial_mode,
            query: String::new(),
            rows: Vec::new(),
            selected: 0,
            search_id: text_input::Id::unique(),
            list_id: scrollable::Id::unique(),
            window_id: None,
            visible,
            stay_resident,
            last_app_scan: Instant::now(),
            assets: AssetCache::default(),
            scroll: ScrollState::new(),
            error: None,
        }
    }

    fn boot_open_tasks(&mut self, load_clip_sync: bool, load_wp_sync: bool) -> Task<Message> {
        self.rows = self.query_rows(self.mode, "");
        let mut tasks = self.open_surface_tasks();
        tasks.push(spawn_refresh_rate());
        tasks.push(self.prepare_visible_assets());
        tasks.push(text_input::focus(self.search_id.clone()));
        if self.engine.clipboard.is_some() && !load_clip_sync {
            tasks.push(spawn_clipboard_load());
        }
        if !load_wp_sync {
            if let Some(wp) = &self.engine.wallpapers {
                tasks.push(spawn_wallpaper_load(wp.dir().to_path_buf()));
            }
        }
        Task::batch(tasks)
    }

    fn boot_daemon_tasks(&mut self) -> Task<Message> {
        self.rows = self.query_rows(LauncherMode::All, "");
        let warm_icons = self.prepare_visible_assets();
        self.rows.clear();
        self.rows.shrink_to_fit();
        let trim = Task::perform(sleep_ms(1_500), |_| Message::TrimMemory);
        Task::batch([spawn_refresh_rate(), warm_icons, trim])
    }

    pub fn boot(
        theme: ThemeConfig,
        theme_path: Option<PathBuf>,
        config: LauncherConfig,
        initial_mode: LauncherMode,
        open_immediately: bool,
        stay_resident: bool,
    ) -> (Self, Task<Message>) {
        let load_clip_sync = open_immediately && initial_mode == LauncherMode::Clipboard;
        let load_wp_sync = open_immediately && initial_mode == LauncherMode::Wallpapers;
        let engine = LauncherEngine::load(config, load_clip_sync, load_wp_sync);
        let mut app = Self::build_initial_state(
            theme,
            theme_path,
            engine,
            initial_mode,
            open_immediately,
            stay_resident,
        );
        let task = if open_immediately {
            app.boot_open_tasks(load_clip_sync, load_wp_sync)
        } else {
            app.boot_daemon_tasks()
        };
        (app, task)
    }

    pub fn namespace(&self) -> String {
        "daleph-launcher".to_string()
    }

    pub fn style(&self, _theme: &iced::Theme) -> iced_layershell::Appearance {
        iced_layershell::Appearance {
            background_color: Color::TRANSPARENT,
            text_color: Color::WHITE,
        }
    }

    pub fn remove_id(&mut self, id: iced::window::Id) {
        if self.window_id == Some(id) {
            self.window_id = None;
            self.visible = false;
            self.clear_transient_on_hide();
        }
    }

    fn open_surface_tasks(&mut self) -> Vec<Task<Message>> {
        if self.window_id.is_none() {
            let id = iced::window::Id::unique();
            self.window_id = Some(id);
            let size = window_size(&self.theme_state.theme);
            return vec![new_layer_shell_task(id, size)];
        }
        vec![
            text_input::focus(self.search_id.clone()),
            scrollable::scroll_to(
                self.list_id.clone(),
                scrollable::AbsoluteOffset { x: 0.0, y: 0.0 },
            ),
        ]
    }

    fn open_refresh_tasks(&mut self) -> Vec<Task<Message>> {
        let mut tasks = vec![self.prepare_visible_assets()];
        if self.engine.clipboard.is_some() {
            tasks.push(spawn_clipboard_load());
        }
        if let Some(wp) = &self.engine.wallpapers {
            tasks.push(spawn_wallpaper_load(wp.dir().to_path_buf()));
        }
        if self.last_app_scan.elapsed() > Duration::from_secs(30) {
            self.last_app_scan = Instant::now();
            tasks.push(spawn_app_scan());
        }
        tasks
    }

    pub(super) fn open_window(&mut self, mode: LauncherMode) -> Task<Message> {
        self.theme_state.reload_if_changed();
        self.visible = true;
        self.mode = mode;
        self.query.clear();
        self.error = None;
        self.selected = 0;
        self.scroll.reset();
        self.rows = self.query_rows(self.mode, "");

        let mut tasks = self.open_surface_tasks();
        tasks.extend(self.open_refresh_tasks());
        Task::batch(tasks)
    }

    pub(super) fn clear_transient_on_hide(&mut self) {
        self.query.clear();
        self.query.shrink_to_fit();
        self.rows.clear();
        self.rows.shrink_to_fit();
        self.assets.clear_thumbnails(true);
        self.scroll.reset();
        self.error = None;
    }

    pub(super) fn close_window(&mut self) -> Task<Message> {
        if !self.stay_resident {
            return Self::exit_clean();
        }
        self.visible = false;
        self.clear_transient_on_hide();
        let Some(id) = self.window_id.take() else {
            return Task::none();
        };
        Task::batch([
            Task::done(Message::RemoveWindow(id)),
            Task::perform(sleep_ms(200), |_| Message::TrimMemory),
        ])
    }

    pub(super) fn exit_clean() -> Task<Message> {
        ipc::cleanup();
        iced::exit()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![Subscription::run(ipc_command_stream)];

        if self.visible {
            subs.push(iced::event::listen_raw(on_unfocus));
            if self.scroll.target_y.is_some() {
                subs.push(iced::window::frames().map(Message::ScrollFrame));
            }
        }

        Subscription::batch(subs)
    }
}
