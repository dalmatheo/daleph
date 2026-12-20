use super::bar::build_bar_zones;
use super::state::{frame_interval_for_monitor, App};
use super::{sleep_ms, Message};
use crate::config::BarConfig;
use crate::modules::system::SystemMessage;
use crate::modules::{SystemState, TrayState, WifiState};
use daleph_theme::ThemeConfig;
use iced::Task;
use std::collections::HashSet;

impl App {
    pub(super) fn handle_reload(&mut self) -> Task<Message> {
        self.reload_config_and_modules();
        let close = self.close_popup();
        let trim = Task::perform(sleep_ms(200), |_| Message::TrimMemory);
        let sync_timeout = self.sync_notification_timeout_task();
        let mut tasks = vec![close, trim, sync_timeout];
        if self.config.monitor.is_none() {
            tasks.push(self.request_monitors_refresh());
        } else {
            tasks.push(self.request_hyprsplit_refresh());
        }
        Task::batch(tasks)
    }

    fn reload_config_and_modules(&mut self) {
        let saved_id = self.config.monitor_id;
        let saved_mon = self.config.monitor.clone();
        self.theme = ThemeConfig::load();
        self.config = match &self.config_path {
            Some(path) => BarConfig::load_from(path),
            None => BarConfig::load(),
        };
        self.config.monitor_id = saved_id;
        self.config.monitor = saved_mon;
        self.frame_interval = frame_interval_for_monitor(self.config.monitor.as_deref());
        self.rebuild_bars_after_reload();
        if !self.uses_tray() {
            self.tray = TrayState::default();
        }
        if !self.uses_system() {
            self.wifi = WifiState::default();
            self.system = SystemState::default();
        }
    }

    fn rebuild_bars_after_reload(&mut self) {
        for bar in &mut self.bars {
            let (left, center, right) =
                build_bar_zones(bar.monitor_id, bar.monitor_name.as_deref(), &self.config);
            bar.left = left;
            bar.center = center;
            bar.right = right;
            bar.anim.clear_workspaces();
            bar.sync_all_animations(true);
        }
    }

    fn sync_notification_timeout_task(&self) -> Task<Message> {
        if !self.uses_system() {
            return Task::none();
        }
        let timeout_ms = self.config.notification_timeout_ms;
        daleph_system::notifications::set_default_timeout_ms(timeout_ms);
        Task::perform(
            daleph_system::notifications::set_default_timeout(timeout_ms),
            |_| Message::Noop,
        )
    }

    pub(super) fn request_occupancy_refresh(&mut self) -> Task<Message> {
        if self.occupancy_in_flight {
            self.occupancy_pending = true;
            return Task::none();
        }
        self.occupancy_in_flight = true;
        self.occupancy_pending = false;
        Task::perform(
            daleph_hyprland::get_occupied_workspaces(),
            Message::WorkspacesOccupied,
        )
    }

    pub(super) fn handle_workspaces_occupied(&mut self, occupied: HashSet<u32>) -> Task<Message> {
        self.occupancy_in_flight = false;
        self.dispatch_to_modules(&Message::WorkspacesOccupied(occupied));
        if self.occupancy_pending {
            self.request_occupancy_refresh()
        } else {
            Task::none()
        }
    }

    pub(super) fn handle_module_event(&mut self, event: Message) -> Task<Message> {
        self.dispatch_to_modules(&event);
        let mut tasks = Vec::new();
        if let Message::Hyprland(ref ev) = event {
            self.handle_hyprland_side_effects(ev, &mut tasks);
        }
        if matches!(event, Message::Tick) && self.uses_system() {
            tasks.push(Task::perform(daleph_system::battery::snapshot(), |bat| {
                Message::System(SystemMessage::BatteryUpdated(bat))
            }));
        }
        Task::batch(tasks)
    }

    fn handle_hyprland_side_effects(
        &mut self,
        ev: &daleph_hyprland::Event,
        tasks: &mut Vec<Task<Message>>,
    ) {
        use daleph_hyprland::Event as HyprEvent;
        if matches!(ev, HyprEvent::WorkspaceActivated(_)) {
            tasks.push(self.close_popup());
        }
        if let HyprEvent::HyprsplitChanged { reason, .. } = ev {
            self.handle_hyprsplit_event(reason, tasks);
            return;
        }
        if is_occupancy_event(ev) && !self.hyprsplit_active {
            tasks.push(self.request_occupancy_refresh());
        }
        if matches!(
            ev,
            HyprEvent::MonitorAdded(_) | HyprEvent::MonitorRemoved(_)
        ) {
            tasks.push(self.request_monitors_refresh());
            tasks.push(Task::perform(sleep_ms(300), |_| Message::RefreshMonitors));
        } else if matches!(ev, HyprEvent::WorkspaceMoved { .. }) {
            tasks.push(self.request_monitors_refresh());
        }
    }

    fn handle_hyprsplit_event(&mut self, reason: &str, tasks: &mut Vec<Task<Message>>) {
        if matches!(
            reason,
            "workspace_active" | "split-workspace" | "split-cycleworkspaces"
        ) {
            tasks.push(self.close_popup());
        }
        if matches!(reason, "monitor_added" | "monitor_removed") {
            tasks.push(self.request_monitors_refresh());
        } else {
            tasks.push(self.request_hyprsplit_refresh());
        }
    }

    fn dispatch_to_modules(&mut self, msg: &Message) {
        for bar in &mut self.bars {
            bar.dispatch(msg);
        }
    }
}

fn is_occupancy_event(ev: &daleph_hyprland::Event) -> bool {
    use daleph_hyprland::Event as HyprEvent;
    matches!(
        ev,
        HyprEvent::WindowOpened { .. }
            | HyprEvent::WindowClosed { .. }
            | HyprEvent::WindowMoved { .. }
            | HyprEvent::WorkspaceCreated(_)
    )
}
