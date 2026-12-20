use super::bar::BarState;
use super::monitors::{effective_frame_interval, resolve_monitor_slots};
use super::{sleep_ms, Message};
use crate::animation::Animator;
use crate::calendar::Calendar;
use crate::config::BarConfig;
use crate::modules::system::SystemMessage;
use crate::modules::{SystemState, TrayState, WifiState};
use daleph_theme::ThemeConfig;
use iced::Task;
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

pub(super) enum PopupContent {
    Calendar(Calendar),
    TrayMenu {
        address: String,
        menu_path: String,
        path: Vec<i32>,
    },
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PopupAlign {
    Center,
    Right,
}

pub(super) struct Popup {
    pub(super) id: iced::window::Id,
    pub(super) content: PopupContent,
    pub(super) ready: bool,
}

pub(super) struct ToastOverlay {
    pub(super) id: iced::window::Id,
    pub(super) size: (u32, u32),
    pub(super) ready: bool,
}

pub struct App {
    pub(super) theme: ThemeConfig,
    pub(super) config: BarConfig,
    pub(super) config_path: Option<PathBuf>,
    pub(super) bars: Vec<BarState>,
    pub(super) popup: Option<Popup>,
    pub(super) popup_bar: Option<usize>,
    pub(super) popup_anim: Animator,
    pub(super) toast_window: Option<ToastOverlay>,
    pub(super) closing_windows: HashSet<iced::window::Id>,
    pub(super) tray: TrayState,
    pub(super) wifi: WifiState,
    pub(super) system: SystemState,
    pub(super) occupancy_in_flight: bool,
    pub(super) occupancy_pending: bool,
    pub(super) hyprsplit_active: bool,
    pub(super) hyprsplit_in_flight: bool,
    pub(super) hyprsplit_pending: bool,
    pub(super) frame_interval: Duration,
}

impl App {
    pub fn boot_with_config(
        theme: ThemeConfig,
        config: BarConfig,
        config_path: Option<PathBuf>,
    ) -> Self {
        let monitors = daleph_hyprland::get_monitor_snapshots_sync();
        let hyprsplit = daleph_hyprland::get_hyprsplit_state_sync();
        let hyprsplit_active = hyprsplit.is_some();
        let bars = init_bars(&config, &monitors, hyprsplit.as_ref());
        let frame_interval = effective_frame_interval(&config, &monitors);
        daleph_system::notifications::set_default_timeout_ms(config.notification_timeout_ms);

        Self {
            bars,
            theme,
            config,
            config_path,
            popup: None,
            popup_bar: None,
            popup_anim: Animator::default(),
            toast_window: None,
            closing_windows: HashSet::new(),
            tray: TrayState::default(),
            wifi: WifiState::default(),
            system: SystemState::default(),
            occupancy_in_flight: false,
            occupancy_pending: false,
            hyprsplit_active,
            hyprsplit_in_flight: false,
            hyprsplit_pending: false,
            frame_interval,
        }
    }

    pub fn startup() -> Task<Message> {
        Task::batch([
            Task::perform(daleph_system::snapshot(), |snap| {
                Message::System(SystemMessage::Snapshot(snap))
            }),
            Task::perform(sleep_ms(3_000), |_| Message::TrimMemory),
        ])
    }

    pub fn namespace(&self) -> String {
        if let Some(mon) = &self.config.monitor {
            format!("daleph-bar-{mon}")
        } else {
            format!("daleph-bar-{}", self.config.monitor_id)
        }
    }

    pub fn style(&self, _theme: &iced::Theme) -> iced_layershell::Appearance {
        iced_layershell::Appearance {
            background_color: iced::Color::TRANSPARENT,
            text_color: iced::Color::WHITE,
        }
    }

    pub(super) fn bar_height(&self) -> u32 {
        self.theme.metrics.bar_height as u32
    }

    pub fn remove_id(&mut self, id: iced::window::Id) {
        self.closing_windows.remove(&id);
        if self.popup.as_ref().is_some_and(|p| p.id == id) {
            self.popup = None;
            self.popup_bar = None;
            self.popup_anim.clear_popup();
            self.wifi.clear_transient();
            self.system.clear_transient();
            self.sync_popup_indicators();
            crate::app::trim_memory();
        }
        if self.toast_window.as_ref().is_some_and(|tw| tw.id == id) {
            self.toast_window = None;
        }
        for (idx, bar) in self.bars.iter().enumerate() {
            if bar.window_id.get() == Some(id) {
                bar.window_id.set(None);
                if self.popup_bar == Some(idx) {
                    self.popup_bar = None;
                }
            }
        }
    }

    pub(super) fn uses_tray(&self) -> bool {
        [&self.config.left, &self.config.center, &self.config.right]
            .iter()
            .any(|zone| zone.iter().any(|name| name == "tray"))
    }

    pub(super) fn uses_system(&self) -> bool {
        [&self.config.left, &self.config.center, &self.config.right]
            .iter()
            .any(|zone| zone.iter().any(|name| name == "system" || name == "wifi"))
    }
}

pub(super) fn frame_interval_for_monitor(monitor: Option<&str>) -> Duration {
    let hz = monitor
        .map(daleph_hyprland::get_monitor_refresh_rate)
        .unwrap_or(60.0)
        .clamp(30.0, 360.0);
    Duration::from_secs_f64(1.0 / hz as f64)
}

fn init_bars(
    config: &BarConfig,
    monitors: &[daleph_hyprland::MonitorSnapshot],
    hyprsplit: Option<&daleph_hyprland::HyprsplitState>,
) -> Vec<BarState> {
    if let Some(mon) = &config.monitor {
        if let Some(hm) = hyprsplit.and_then(|hs| hs.monitor(mon).map(|m| (hs.count, m))) {
            return vec![BarState::new_with_hyprsplit(
                mon.clone(),
                hm.0,
                hm.1,
                config,
            )];
        }
        return vec![BarState::new(config.monitor_id, Some(mon.clone()), config)];
    }
    if monitors.is_empty() {
        return vec![BarState::new(0, Some("default".to_string()), config)];
    }
    let occupied = daleph_hyprland::get_occupied_workspaces_sync();
    let slots = resolve_monitor_slots(
        monitors,
        config.workspaces_per_monitor,
        config.split_workspaces,
    );
    slots
        .into_iter()
        .map(|(m, slot)| build_initial_bar(m, slot, &occupied, hyprsplit, config))
        .collect()
}

fn build_initial_bar(
    m: daleph_hyprland::MonitorSnapshot,
    slot: u32,
    occupied: &HashSet<u32>,
    hyprsplit: Option<&daleph_hyprland::HyprsplitState>,
    config: &BarConfig,
) -> BarState {
    if let Some((count, hm)) = hyprsplit.and_then(|hs| hs.monitor(&m.name).map(|hm| (hs.count, hm)))
    {
        BarState::new_with_hyprsplit(m.name, count, hm, config)
    } else {
        BarState::new_with_state(
            slot,
            Some(m.name),
            Some(m.active_workspace),
            occupied,
            config,
        )
    }
}
