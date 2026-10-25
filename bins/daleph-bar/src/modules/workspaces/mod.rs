#[cfg(test)]
mod tests;
mod view;

use super::{Module, ViewContext};
use crate::animation::{
    AnimId, Animator, Easing, WORKSPACE_ACTIVE_DURATION, WORKSPACE_OCCUPIED_DURATION,
};
use crate::Message;
use daleph_hyprland::{
    get_active_workspace_for_monitor, get_occupied_workspaces_sync, Event as HyprEvent,
};
use iced::Element;
use std::collections::HashSet;

#[derive(Debug)]
pub struct Workspaces {
    pub(super) active_raw: u32,
    pub(super) occupied_mask: u64,
    pub(super) monitor_id: u32,
    pub(super) monitor_name: Option<String>,
    pub(super) split_active: bool,
    pub(super) workspaces_per_monitor: u32,
}

impl Workspaces {
    pub fn new(
        monitor_id: u32,
        monitor_name: Option<&str>,
        workspaces_per_monitor: u32,
        split_active: bool,
    ) -> Self {
        let active_from_hyprland = monitor_name.and_then(get_active_workspace_for_monitor);
        let initial = get_occupied_workspaces_sync();
        Self::new_with_state(
            monitor_id,
            monitor_name,
            active_from_hyprland,
            &initial,
            workspaces_per_monitor,
            split_active,
        )
    }

    pub fn new_with_state(
        monitor_id: u32,
        monitor_name: Option<&str>,
        active_override: Option<u32>,
        occupied: &HashSet<u32>,
        workspaces_per_monitor: u32,
        split_active: bool,
    ) -> Self {
        let mut ws = Self {
            active_raw: 1,
            occupied_mask: 0,
            monitor_id,
            monitor_name: monitor_name.map(str::to_string),
            split_active,
            workspaces_per_monitor,
        };
        ws.active_raw = active_override
            .filter(|id| !ws.split_active || ws.belongs_to_this_bar(*id))
            .unwrap_or_else(|| ws.base_raw());
        ws.set_occupied(occupied);
        ws
    }

    #[inline]
    pub(super) fn bit_for(raw_id: u32) -> u64 {
        if (1..=64).contains(&raw_id) {
            1u64 << (raw_id - 1)
        } else {
            0
        }
    }

    #[inline]
    pub(super) fn is_occupied(&self, raw_id: u32) -> bool {
        (self.occupied_mask & Self::bit_for(raw_id)) != 0
    }

    pub(super) fn base_raw(&self) -> u32 {
        if self.split_active {
            self.monitor_id * self.workspaces_per_monitor + 1
        } else {
            1
        }
    }

    fn belongs_to_this_bar(&self, raw_id: u32) -> bool {
        if !self.split_active {
            return raw_id >= 1 && raw_id <= self.workspaces_per_monitor;
        }
        let min = self.monitor_id * self.workspaces_per_monitor + 1;
        let max = (self.monitor_id + 1) * self.workspaces_per_monitor;
        raw_id >= min && raw_id <= max
    }

    pub(super) fn to_display_num(&self, raw_id: u32) -> u32 {
        if self.split_active {
            ((raw_id - 1) % self.workspaces_per_monitor) + 1
        } else {
            raw_id
        }
    }

    fn set_occupied(&mut self, all_occupied: &HashSet<u32>) -> bool {
        let mut next_mask = 0u64;
        for &id in all_occupied {
            if self.belongs_to_this_bar(id) {
                next_mask |= Self::bit_for(id);
            }
        }
        if next_mask == self.occupied_mask {
            false
        } else {
            self.occupied_mask = next_mask;
            true
        }
    }

    fn activate(&mut self, id: u32) -> bool {
        if self.belongs_to_this_bar(id) && self.active_raw != id {
            self.active_raw = id;
            true
        } else {
            false
        }
    }

    fn clear_occupied(&mut self, id: u32) -> bool {
        let bit = Self::bit_for(id);
        let had = (self.occupied_mask & bit) != 0;
        self.occupied_mask &= !bit;
        had
    }

    fn mark_occupied(&mut self, id: u32) -> bool {
        if !self.belongs_to_this_bar(id) {
            return false;
        }
        let bit = Self::bit_for(id);
        let is_new = (self.occupied_mask & bit) == 0;
        self.occupied_mask |= bit;
        is_new
    }

    fn sync_monitor_bar(
        &mut self,
        monitor_id: u32,
        active_workspace: u32,
        occupied: &HashSet<u32>,
    ) -> bool {
        let slot_changed = self.monitor_id != monitor_id;
        self.monitor_id = monitor_id;
        let next_active = if !self.split_active || self.belongs_to_this_bar(active_workspace) {
            active_workspace
        } else {
            self.base_raw()
        };
        let active_changed = self.active_raw != next_active;
        self.active_raw = next_active;
        let occ_changed = self.set_occupied(occupied);
        slot_changed || active_changed || occ_changed
    }
}

impl Module for Workspaces {
    fn update(&mut self, message: &Message) -> bool {
        match message {
            Message::Hyprland(HyprEvent::WorkspaceActivated(id)) => self.activate(*id),
            Message::Hyprland(HyprEvent::MonitorFocused { monitor, workspace }) => {
                if self
                    .monitor_name
                    .as_deref()
                    .is_some_and(|name| name != monitor)
                {
                    return false;
                }
                workspace
                    .trim()
                    .parse::<u32>()
                    .is_ok_and(|id| self.activate(id))
            }
            Message::Hyprland(HyprEvent::WorkspaceDestroyed(id)) => self.clear_occupied(*id),
            Message::Hyprland(HyprEvent::WindowOpened { workspace, .. }) => workspace
                .trim()
                .parse::<u32>()
                .is_ok_and(|id| self.mark_occupied(id)),
            Message::WorkspacesOccupied(occupied) => self.set_occupied(occupied),
            Message::MonitorBarSynced {
                monitor_name,
                monitor_id,
                active_workspace,
                occupied,
            } if self.monitor_name.as_deref() == Some(monitor_name.as_str()) => {
                self.sync_monitor_bar(*monitor_id, *active_workspace, occupied)
            }
            _ => false,
        }
    }

    fn sync_animations(&self, anim: &mut Animator, immediate: bool) {
        let base = self.base_raw();
        for offset in 0..self.workspaces_per_monitor {
            let raw_id = base + offset;
            let active_target = if raw_id == self.active_raw { 1.0 } else { 0.0 };
            let occupied_target = if self.is_occupied(raw_id) { 1.0 } else { 0.0 };
            sync_slot(anim, raw_id, active_target, occupied_target, immediate);
        }
    }

    fn view(&self, ctx: &ViewContext<'_>) -> Element<'_, Message> {
        view::render_workspaces(self, ctx)
    }
}

fn sync_slot(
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
