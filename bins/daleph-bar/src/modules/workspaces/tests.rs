use super::*;

fn sample_workspaces() -> Workspaces {
    Workspaces {
        active_raw: 1,
        occupied_mask: Workspaces::bit_for(1),
        monitor_id: 0,
        monitor_name: Some("eDP-1".into()),
        split_active: true,
        workspaces_per_monitor: 5,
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
