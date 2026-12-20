use super::bar::BarState;
use super::hyprsplit::{sync_bar_with_hyprsplit, sync_existing_bar};
use super::state::App;
use super::Message;
use crate::config::BarConfig;
use daleph_hyprland::{HyprsplitState, MonitorSnapshot};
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
                    daleph_hyprland::get_hyprsplit_state(),
                )
            },
            |(monitors, occupied, hyprsplit)| {
                Message::MonitorsSynced(monitors, occupied, hyprsplit)
            },
        )
    }

    pub(super) fn handle_monitors_synced(
        &mut self,
        monitors: Vec<MonitorSnapshot>,
        occupied: HashSet<u32>,
        hyprsplit: Option<HyprsplitState>,
    ) -> Task<Message> {
        self.frame_interval = effective_frame_interval(&self.config, &monitors);
        self.hyprsplit_active = hyprsplit.is_some();
        if let Some(target) = self.config.monitor.clone() {
            if let Some(m) = monitors.into_iter().find(|m| m.name == target) {
                sync_single_bar(
                    &mut self.bars,
                    &m,
                    &occupied,
                    hyprsplit.as_ref(),
                    &self.config,
                );
            }
            return Task::none();
        }
        let slots = resolve_monitor_slots(
            &monitors,
            self.config.workspaces_per_monitor,
            self.config.split_workspaces,
        );
        self.reconcile_bars(slots, &occupied, hyprsplit.as_ref())
    }

    fn reconcile_bars(
        &mut self,
        slots: Vec<(MonitorSnapshot, u32)>,
        occupied: &HashSet<u32>,
        hyprsplit: Option<&HyprsplitState>,
    ) -> Task<Message> {
        let popup_mon = self
            .popup_bar
            .and_then(|idx| self.bars.get(idx)?.monitor_name.clone());
        let mut by_name = drain_bars_by_name(&mut self.bars);
        self.bars = if slots.is_empty() {
            vec![take_or_fallback(by_name, &self.config)]
        } else {
            rebuild_bar_list(&mut by_name, slots, occupied, hyprsplit, &self.config)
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
    occupied: &HashSet<u32>,
    hyprsplit: Option<&HyprsplitState>,
    config: &BarConfig,
) {
    let Some(bar) = bars
        .iter_mut()
        .find(|b| b.monitor_name.as_deref() == Some(mon.name.as_str()))
    else {
        return;
    };
    if let Some((count, hm)) = hyprsplit.and_then(|hs| hs.monitor(&mon.name).map(|m| (hs.count, m)))
    {
        sync_bar_with_hyprsplit(bar, count, hm);
    } else {
        sync_existing_bar(bar, mon, mon.id, occupied, config);
    }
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
    hyprsplit: Option<&HyprsplitState>,
    config: &BarConfig,
) -> Vec<BarState> {
    slots
        .into_iter()
        .map(|(mon, slot)| rebuild_one_bar(by_name, mon, slot, occupied, hyprsplit, config))
        .collect()
}

fn rebuild_one_bar(
    by_name: &mut HashMap<String, BarState>,
    mon: MonitorSnapshot,
    slot: u32,
    occupied: &HashSet<u32>,
    hyprsplit: Option<&HyprsplitState>,
    config: &BarConfig,
) -> BarState {
    let hs_mon = hyprsplit.and_then(|hs| hs.monitor(&mon.name).map(|hm| (hs.count, hm)));
    match (by_name.remove(&mon.name), hs_mon) {
        (Some(mut existing), Some((count, hm))) => {
            sync_bar_with_hyprsplit(&mut existing, count, hm);
            existing
        }
        (Some(mut existing), None) => {
            sync_existing_bar(&mut existing, &mon, slot, occupied, config);
            existing
        }
        (None, Some((count, hm))) => BarState::new_with_hyprsplit(mon.name, count, hm, config),
        (None, None) => BarState::new_with_state(
            slot,
            Some(mon.name),
            Some(mon.active_workspace),
            occupied,
            config,
        ),
    }
}
