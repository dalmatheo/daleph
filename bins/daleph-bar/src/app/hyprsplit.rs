use super::bar::BarState;
use super::state::App;
use super::Message;
use crate::config::BarConfig;
use daleph_hyprland::{HyprsplitMonitor, HyprsplitState, MonitorSnapshot};
use iced::Task;
use std::collections::HashSet;

impl App {
    pub(super) fn request_hyprsplit_refresh(&mut self) -> Task<Message> {
        if self.hyprsplit_in_flight {
            self.hyprsplit_pending = true;
            return Task::none();
        }
        self.hyprsplit_in_flight = true;
        self.hyprsplit_pending = false;
        Task::perform(
            daleph_hyprland::get_hyprsplit_state(),
            Message::HyprsplitSynced,
        )
    }

    pub(super) fn handle_hyprsplit_synced(
        &mut self,
        state: Option<HyprsplitState>,
    ) -> Task<Message> {
        self.hyprsplit_in_flight = false;
        let mut tasks = Vec::new();
        match state {
            Some(hs) => {
                self.hyprsplit_active = true;
                sync_bars_with_hyprsplit(&mut self.bars, &hs);
            }
            None if self.hyprsplit_active => {
                self.hyprsplit_active = false;
                tasks.push(self.request_monitors_refresh());
            }
            None => {}
        }
        if self.hyprsplit_pending {
            tasks.push(self.request_hyprsplit_refresh());
        }
        Task::batch(tasks)
    }
}

pub(super) fn sync_bars_with_hyprsplit(bars: &mut [BarState], hs: &HyprsplitState) {
    for bar in bars {
        if let Some(hm) = bar.monitor_name.as_deref().and_then(|n| hs.monitor(n)) {
            sync_bar_with_hyprsplit(bar, hs.count, hm);
        }
    }
}

pub(super) fn sync_bar_with_hyprsplit(bar: &mut BarState, count: u32, mon: &HyprsplitMonitor) {
    let next_count = count.max(1);
    let layout_changed = bar.monitor_id != mon.slot || bar.workspaces_count != next_count;
    bar.monitor_id = mon.slot;
    bar.workspaces_count = next_count;
    if layout_changed {
        bar.anim.clear_workspaces();
    }
    let msg = Message::HyprsplitMonitorSynced {
        count: next_count,
        monitor: mon.clone(),
    };
    bar.dispatch(&msg);
    if layout_changed {
        bar.sync_all_animations(true);
    }
}

pub(super) fn sync_existing_bar(
    bar: &mut BarState,
    mon: &MonitorSnapshot,
    slot: u32,
    occupied: &HashSet<u32>,
    config: &BarConfig,
) {
    let count = config.workspaces_per_monitor.max(1);
    let layout_changed = bar.monitor_id != slot || bar.workspaces_count != count;
    bar.monitor_id = slot;
    bar.workspaces_count = count;
    if layout_changed {
        bar.anim.clear_workspaces();
    }
    let msg = Message::MonitorBarSynced {
        monitor_name: mon.name.clone(),
        monitor_id: slot,
        active_workspace: mon.active_workspace,
        occupied: occupied.clone(),
    };
    bar.dispatch(&msg);
    if layout_changed {
        bar.sync_all_animations(true);
    }
}
