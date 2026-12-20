use super::Workspaces;
use crate::animation::{
    AnimId, Animator, Easing, WORKSPACE_ACTIVE_DURATION, WORKSPACE_OCCUPIED_DURATION,
};
use daleph_hyprland::HyprsplitMonitor;
use std::collections::HashSet;

impl Workspaces {
    pub fn new_with_hyprsplit(
        monitor_name: Option<&str>,
        count: u32,
        mon: &HyprsplitMonitor,
        default_workspaces_per_monitor: u32,
        default_split_active: bool,
    ) -> Self {
        let count = count.max(1);
        let (occupied_mask, urgent_mask) = hyprsplit_masks(mon, count);
        let active_raw = if mon.active_global > 0 {
            mon.active_global
        } else {
            mon.slot * count + 1
        };
        Self {
            active_raw,
            occupied_mask,
            urgent_mask,
            monitor_id: mon.slot,
            monitor_name: monitor_name.map(str::to_string),
            split_active: true,
            workspaces_per_monitor: count,
            hyprsplit_active: true,
            default_split_active,
            default_workspaces_per_monitor,
        }
    }

    pub(super) fn local_bit(&self, raw_id: u32) -> u64 {
        if self.belongs_to_this_bar(raw_id) {
            Self::bit_for(self.to_display_num(raw_id))
        } else {
            0
        }
    }

    pub(super) fn set_occupied(&mut self, all_occupied: &HashSet<u32>) -> bool {
        let mut next_mask = 0u64;
        for &id in all_occupied {
            next_mask |= self.local_bit(id);
        }
        if next_mask == self.occupied_mask {
            false
        } else {
            self.occupied_mask = next_mask;
            true
        }
    }

    pub(super) fn sync_hyprsplit_monitor(&mut self, count: u32, mon: &HyprsplitMonitor) -> bool {
        let next_count = count.max(1);
        let (next_occ, next_urg) = hyprsplit_masks(mon, next_count);
        let next_active = if mon.active_global > 0 {
            mon.active_global
        } else {
            mon.slot * next_count + 1
        };
        let changed = !self.hyprsplit_active
            || !self.split_active
            || self.monitor_id != mon.slot
            || self.workspaces_per_monitor != next_count
            || self.active_raw != next_active
            || self.occupied_mask != next_occ
            || self.urgent_mask != next_urg;
        self.hyprsplit_active = true;
        self.split_active = true;
        self.monitor_id = mon.slot;
        self.workspaces_per_monitor = next_count;
        self.active_raw = next_active;
        self.occupied_mask = next_occ;
        self.urgent_mask = next_urg;
        changed
    }

    pub(super) fn sync_monitor_bar(
        &mut self,
        monitor_id: u32,
        active_workspace: u32,
        occupied: &HashSet<u32>,
    ) -> bool {
        let mode_changed = self.hyprsplit_active
            || self.split_active != self.default_split_active
            || self.workspaces_per_monitor != self.default_workspaces_per_monitor
            || self.urgent_mask != 0;
        let slot_changed = self.monitor_id != monitor_id;
        self.hyprsplit_active = false;
        self.urgent_mask = 0;
        self.split_active = self.default_split_active;
        self.workspaces_per_monitor = self.default_workspaces_per_monitor;
        self.monitor_id = monitor_id;
        let next_active = if !self.split_active || self.belongs_to_this_bar(active_workspace) {
            active_workspace
        } else {
            self.base_raw()
        };
        let active_changed = self.active_raw != next_active;
        self.active_raw = next_active;
        let occ_changed = self.set_occupied(occupied);
        mode_changed || slot_changed || active_changed || occ_changed
    }
}

fn hyprsplit_masks(mon: &HyprsplitMonitor, count: u32) -> (u64, u64) {
    let mut occupied = 0u64;
    let mut urgent = 0u64;
    for ws in &mon.workspaces {
        if ws.local >= 1 && ws.local <= count {
            let bit = Workspaces::bit_for(ws.local);
            if ws.occupied || ws.windows > 0 {
                occupied |= bit;
            }
            if ws.urgent {
                urgent |= bit;
            }
        }
    }
    (occupied, urgent)
}

pub(super) fn sync_slot(
    anim: &mut Animator,
    raw_id: u32,
    active_target: f32,
    occupied_target: f32,
    immediate: bool,
) {
    if immediate {
        anim.set_immediate(AnimId::WorkspaceActive(raw_id), active_target);
        anim.set_immediate(AnimId::WorkspaceOccupied(raw_id), occupied_target);
        return;
    }
    anim.set(
        AnimId::WorkspaceActive(raw_id),
        active_target,
        WORKSPACE_ACTIVE_DURATION,
        Easing::EaseOutCubic,
    );
    anim.set(
        AnimId::WorkspaceOccupied(raw_id),
        occupied_target,
        WORKSPACE_OCCUPIED_DURATION,
        Easing::EaseOutCubic,
    );
}
