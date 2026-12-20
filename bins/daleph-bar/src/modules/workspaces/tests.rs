use super::*;
use crate::animation::AnimId;
use daleph_hyprland::{HyprsplitMonitor, HyprsplitWorkspace};

fn sample_workspaces() -> Workspaces {
    Workspaces {
        active_raw: 1,
        occupied_mask: Workspaces::bit_for(1),
        urgent_mask: 0,
        monitor_id: 0,
        monitor_name: Some("eDP-1".into()),
        split_active: true,
        workspaces_per_monitor: 5,
        hyprsplit_active: false,
        default_split_active: true,
        default_workspaces_per_monitor: 5,
    }
}

fn sample_hyprsplit_mon(
    name: &str,
    slot: u32,
    active_global: u32,
    workspaces: Vec<HyprsplitWorkspace>,
) -> HyprsplitMonitor {
    HyprsplitMonitor {
        id: slot as i64,
        slot,
        name: name.into(),
        focused: true,
        range_start: slot * 32 + 1,
        range_end: (slot + 1) * 32,
        active_local: ((active_global - 1) % 32) + 1,
        active_global,
        workspaces,
    }
}

#[test]
fn occupancy_filters_to_this_monitor_and_detects_changes() {
    let mut ws = sample_workspaces();
    assert!(!ws.update(&Message::WorkspacesOccupied(HashSet::from([1, 7]))));
    assert!(ws.update(&Message::WorkspacesOccupied(HashSet::from([1, 3, 7]))));
    assert!(ws.is_occupied(3));
    assert!(!ws.is_occupied(7));

    assert!(ws.update(&Message::Hyprland(HyprEvent::WorkspaceDestroyed(3))));
    assert!(!ws.is_occupied(3));
}

#[test]
fn sync_animations_sets_active_and_occupied_channels() {
    let mut ws = sample_workspaces();
    ws.occupied_mask |= Workspaces::bit_for(4);
    let mut anim = Animator::default();
    ws.sync_animations(&mut anim, true);

    assert_eq!(anim.value(AnimId::WorkspaceActive(1)), 1.0);
    assert_eq!(anim.value(AnimId::WorkspaceActive(4)), 0.0);
    assert_eq!(anim.value(AnimId::WorkspaceOccupied(4)), 1.0);
    assert_eq!(anim.value(AnimId::WorkspaceOccupied(2)), 0.0);
    assert!(!anim.is_animating());
}

#[test]
fn filters_monitor_focused_and_syncs_on_monitor_bar_synced() {
    let mut ws = sample_workspaces();
    assert!(!ws.update(&Message::Hyprland(HyprEvent::MonitorFocused {
        monitor: "HDMI-A-1".into(),
        workspace: "3".into(),
    })));
    assert_eq!(ws.active_raw, 1);

    assert!(ws.update(&Message::Hyprland(HyprEvent::MonitorFocused {
        monitor: "eDP-1".into(),
        workspace: "3".into(),
    })));
    assert_eq!(ws.active_raw, 3);

    assert!(!ws.update(&Message::MonitorBarSynced {
        monitor_name: "HDMI-A-1".into(),
        monitor_id: 1,
        active_workspace: 6,
        occupied: HashSet::from([6]),
    }));

    assert!(ws.update(&Message::MonitorBarSynced {
        monitor_name: "eDP-1".into(),
        monitor_id: 2,
        active_workspace: 12,
        occupied: HashSet::from([1, 12, 13]),
    }));
    assert_eq!(ws.monitor_id, 2);
    assert_eq!(ws.active_raw, 12);
    assert!(ws.is_occupied(13));
    assert!(!ws.is_occupied(1));
}

#[test]
fn syncs_hyprsplit_high_slots_urgency_and_falls_back() {
    let mut ws = sample_workspaces();
    let mon = sample_hyprsplit_mon(
        "eDP-1",
        2,
        66,
        vec![
            HyprsplitWorkspace {
                local: 2,
                global: 66,
                windows: 1,
                active: true,
                occupied: true,
                urgent: false,
                persistent: true,
            },
            HyprsplitWorkspace {
                local: 3,
                global: 67,
                windows: 2,
                active: false,
                occupied: true,
                urgent: true,
                persistent: true,
            },
        ],
    );

    assert!(ws.update(&Message::HyprsplitMonitorSynced {
        count: 32,
        monitor: mon,
    }));
    assert!(ws.hyprsplit_active);
    assert_eq!(ws.monitor_id, 2);
    assert_eq!(ws.workspaces_per_monitor, 32);
    assert_eq!(ws.active_raw, 66);
    assert!(ws.is_occupied(66));
    assert!(ws.is_urgent(67));
    assert!(!ws.is_urgent(66));

    assert!(ws.update(&Message::Hyprland(HyprEvent::HyprsplitChanged {
        reason: "workspace_active".into(),
        monitor: "eDP-1".into(),
        slot: 2,
        active_local: 3,
        active_global: 67,
    })));
    assert_eq!(ws.active_raw, 67);

    assert!(ws.update(&Message::MonitorBarSynced {
        monitor_name: "eDP-1".into(),
        monitor_id: 0,
        active_workspace: 2,
        occupied: HashSet::from([2]),
    }));
    assert!(!ws.hyprsplit_active);
    assert_eq!(ws.workspaces_per_monitor, 5);
    assert_eq!(ws.urgent_mask, 0);
    assert_eq!(ws.active_raw, 2);
}
