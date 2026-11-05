use super::bar::BarState;
use super::state::App;
use super::Message;
use crate::config::BarConfig;
use daleph_hyprland::MonitorSnapshot;
use iced::Task;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

pub(super) fn resolve_monitor_slots(
    monitors: &[MonitorSnapshot],
    workspaces_per_monitor: u32,
    split_workspaces: bool,
) -> Vec<(MonitorSnapshot, u32)> {
    let per = workspaces_per_monitor.max(1);
    let native_ids: HashSet<u32> = monitors.iter().map(|m| m.id).collect();
    let mut claimed = HashSet::with_capacity(monitors.len());
    monitors
        .iter()
        .map(|m| {
            let slot = pick_slot(m, per, split_workspaces, &native_ids, &claimed);
            claimed.insert(slot);
            (m.clone(), slot)
        })
        .collect()
}

fn pick_slot(
    m: &MonitorSnapshot,
    per: u32,
    split_workspaces: bool,
    native_ids: &HashSet<u32>,
    claimed: &HashSet<u32>,
) -> u32 {
    if !split_workspaces {
        return m.id;
    }
    if let Some(ws_slot) = m.active_workspace.checked_sub(1).map(|w| w / per) {
        if ws_slot != m.id && !native_ids.contains(&ws_slot) && !claimed.contains(&ws_slot) {
            return ws_slot;
        }
    }
    if claimed.contains(&m.id) {
        (0..).find(|s| !claimed.contains(s)).unwrap_or(m.id)
    } else {
        m.id
    }
}

pub(super) fn effective_frame_interval(
    config: &BarConfig,
    monitors: &[MonitorSnapshot],
) -> Duration {
    let hz = if let Some(target) = config.monitor.as_deref() {
        monitors
            .iter()
            .find(|m| m.name == target)
            .map(|m| m.refresh_rate)
            .unwrap_or_else(|| daleph_hyprland::get_monitor_refresh_rate(target))
    } else {
        monitors
            .iter()
            .map(|m| m.refresh_rate)
            .fold(60.0f32, f32::max)
    };
    Duration::from_secs_f64(1.0 / hz.clamp(30.0, 360.0) as f64)
}

impl App {
    pub(super) fn request_monitors_refresh(&self) -> Task<Message> {
        Task::perform(
            async {
                tokio::join!(
                    daleph_hyprland::get_monitors(),
                    daleph_hyprland::get_occupied_workspaces(),
                )
            },
            |(monitors, occupied)| Message::MonitorsSynced(monitors, occupied),
        )
    }

    pub(super) fn handle_monitors_synced(
        &mut self,
        monitors: Vec<MonitorSnapshot>,
        occupied: HashSet<u32>,
    ) -> Task<Message> {
        self.frame_interval = effective_frame_interval(&self.config, &monitors);
        if let Some(target) = self.config.monitor.clone() {
            if let Some(m) = monitors.into_iter().find(|m| m.name == target) {
                sync_single_bar(&mut self.bars, &m, m.id, &occupied);
            }
            return Task::none();
        }
        let slots = resolve_monitor_slots(
            &monitors,
            self.config.workspaces_per_monitor,
            self.config.split_workspaces,
        );
        self.reconcile_bars(slots, &occupied)
    }

    fn reconcile_bars(
        &mut self,
        slots: Vec<(MonitorSnapshot, u32)>,
        occupied: &HashSet<u32>,
    ) -> Task<Message> {
        let popup_mon = self
            .popup_bar
            .and_then(|idx| self.bars.get(idx)?.monitor_name.clone());
        let mut by_name = drain_bars_by_name(&mut self.bars);

        self.bars = if slots.is_empty() {
            vec![take_or_fallback(by_name, &self.config)]
        } else {
            rebuild_bar_list(&mut by_name, slots, occupied, &self.config)
        };
        self.remap_popup_after_reconcile(popup_mon)
    }

    fn remap_popup_after_reconcile(&mut self, popup_mon: Option<String>) -> Task<Message> {
        let Some(name) = popup_mon else {
            return Task::none();
        };
        if let Some(idx) = self
            .bars
            .iter()
            .position(|b| b.monitor_name.as_deref() == Some(name.as_str()))
        {
            self.popup_bar = Some(idx);
            self.sync_popup_indicators();
            Task::none()
        } else {
            self.popup_bar = None;
            self.close_popup()
        }
    }
}

fn sync_single_bar(
    bars: &mut [BarState],
    mon: &MonitorSnapshot,
    slot: u32,
    occupied: &HashSet<u32>,
) {
    let Some(bar) = bars
        .iter_mut()
        .find(|b| b.monitor_name.as_deref() == Some(mon.name.as_str()))
    else {
        return;
    };
    sync_existing_bar(bar, mon, slot, occupied);
}

fn drain_bars_by_name(bars: &mut Vec<BarState>) -> HashMap<String, BarState> {
    let mut map = HashMap::with_capacity(bars.len());
    for bar in bars.drain(..) {
        if let Some(name) = bar.monitor_name.clone() {
            map.insert(name, bar);
        }
    }
    map
}

fn take_or_fallback(mut by_name: HashMap<String, BarState>, config: &BarConfig) -> BarState {
    by_name
        .remove("default")
        .unwrap_or_else(|| BarState::new(0, Some("default".to_string()), config))
}

fn rebuild_bar_list(
    by_name: &mut HashMap<String, BarState>,
    slots: Vec<(MonitorSnapshot, u32)>,
    occupied: &HashSet<u32>,
    config: &BarConfig,
) -> Vec<BarState> {
    let mut next = Vec::with_capacity(slots.len());
    for (mon, slot) in slots {
        let bar = match by_name.remove(&mon.name) {
            Some(mut existing) => {
                sync_existing_bar(&mut existing, &mon, slot, occupied);
                existing
            }
            None => BarState::new_with_state(
                slot,
                Some(mon.name),
                Some(mon.active_workspace),
                occupied,
                config,
            ),
        };
        next.push(bar);
    }
    next
}

fn sync_existing_bar(
    bar: &mut BarState,
    mon: &MonitorSnapshot,
    slot: u32,
    occupied: &HashSet<u32>,
) {
    let slot_changed = bar.monitor_id != slot;
    bar.monitor_id = slot;
    if slot_changed {
        bar.anim.clear_workspaces();
    }
    let msg = Message::MonitorBarSynced {
        monitor_name: mon.name.clone(),
        monitor_id: slot,
        active_workspace: mon.active_workspace,
        occupied: occupied.clone(),
    };
    bar.dispatch(&msg);
    if slot_changed {
        bar.sync_all_animations(true);
    }
}
