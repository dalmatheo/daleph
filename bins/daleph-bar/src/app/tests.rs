use super::monitors::resolve_monitor_slots;
use super::state::{Popup, PopupContent};
use super::{App, Message};
use crate::config::BarConfig;
use daleph_hyprland::{HyprsplitMonitor, HyprsplitState, HyprsplitWorkspace, MonitorSnapshot};
use daleph_theme::ThemeConfig;
use daleph_tray::{Icon, Item, ItemUpdate, MenuEntry, MenuKind, Status, TrayEvent};
use std::collections::HashSet;

fn test_app() -> App {
    App::boot_with_config(ThemeConfig::fallback(), BarConfig::default(), None)
}

fn sample_item(address: &str, menu_path: Option<&str>) -> Item {
    Item {
        address: address.into(),
        id: address.into(),
        title: Some("App".into()),
        status: Status::Active,
        icon: Icon::None,
        item_is_menu: false,
        menu_path: menu_path.map(Into::into),
    }
}

fn menu_item(id: i32, label: &str, children: Vec<MenuEntry>) -> MenuEntry {
    MenuEntry {
        id,
        label: label.into(),
        enabled: true,
        kind: MenuKind::Item,
        children,
    }
}

fn app_with_open_tray_menu(address: &str, menu: Vec<MenuEntry>) -> App {
    let mut app = test_app();
    let _ = app.update(Message::Tray(TrayEvent::Added(sample_item(
        address,
        Some("/Menu"),
    ))));
    let _ = app.update(Message::Tray(TrayEvent::Updated {
        address: address.into(),
        update: ItemUpdate::Menu(menu),
    }));
    let _ = app.open_tray_menu(0, address.into());
    app
}

#[test]
fn removing_tray_app_closes_its_open_menu() {
    let mut app = app_with_open_tray_menu(":1.10", vec![menu_item(1, "Quit", vec![])]);
    assert!(app.popup.is_some());

    let _ = app.update(Message::Tray(TrayEvent::Removed(":1.10".into())));
    assert!(app.popup.is_none());
}

#[test]
fn removing_other_tray_app_keeps_open_menu() {
    let mut app = app_with_open_tray_menu(":1.10", vec![menu_item(1, "Quit", vec![])]);
    let _ = app.update(Message::Tray(TrayEvent::Added(sample_item(":1.20", None))));
    assert!(app.popup.is_some());

    let _ = app.update(Message::Tray(TrayEvent::Removed(":1.20".into())));
    assert!(app.popup.is_some());
}

#[test]
fn emptying_menu_closes_open_popup_and_missing_submenu_pops_back() {
    let submenu = vec![menu_item(1, "Status", vec![menu_item(2, "Online", vec![])])];
    let mut app = app_with_open_tray_menu(":1.10", submenu);
    if let Some(Popup {
        content: PopupContent::TrayMenu { path, .. },
        ..
    }) = &mut app.popup
    {
        path.push(1);
    }

    let _ = app.update(Message::Tray(TrayEvent::Updated {
        address: ":1.10".into(),
        update: ItemUpdate::Menu(vec![menu_item(3, "Quit", vec![])]),
    }));
    assert!(matches!(
        &app.popup,
        Some(Popup { content: PopupContent::TrayMenu { path, .. }, .. }) if path.is_empty()
    ));

    let _ = app.update(Message::Tray(TrayEvent::Updated {
        address: ":1.10".into(),
        update: ItemUpdate::Menu(vec![]),
    }));
    assert!(app.popup.is_none());
}

fn snap(name: &str, id: u32, active_workspace: u32, refresh_rate: f32) -> MonitorSnapshot {
    MonitorSnapshot {
        name: name.into(),
        id,
        active_workspace,
        refresh_rate,
    }
}

#[test]
fn replugged_monitor_reclaims_unclaimed_workspace_slot() {
    let replugged = resolve_monitor_slots(
        &[snap("eDP-1", 0, 1, 60.0), snap("DP-1", 2, 6, 144.0)],
        5,
        true,
    );
    assert_eq!(replugged[0].1, 0);
    assert_eq!(replugged[1].1, 1);

    let colliding = resolve_monitor_slots(
        &[snap("eDP-1", 0, 1, 60.0), snap("DP-1", 1, 2, 144.0)],
        5,
        true,
    );
    assert_eq!(colliding[0].1, 0);
    assert_eq!(colliding[1].1, 1);
}

#[test]
fn monitor_hotplug_reconciles_bars_and_popup_ownership() {
    let mut app = test_app();
    app.config.monitor = None;
    let edp_win = iced::window::Id::unique();

    let _ = app.update(Message::MonitorsSynced(
        vec![snap("eDP-1", 0, 1, 144.0)],
        HashSet::from([1]),
        None,
    ));
    assert_eq!(app.bars.len(), 1);
    app.bars[0].window_id.set(Some(edp_win));
    let _ = app.update(Message::ToggleCalendar(0));
    assert_eq!(app.popup_bar, Some(0));

    let _ = app.update(Message::MonitorsSynced(
        vec![snap("eDP-1", 0, 1, 144.0), snap("HDMI-A-1", 1, 6, 60.0)],
        HashSet::from([1, 6]),
        None,
    ));
    assert_eq!(app.bars.len(), 2);
    assert_eq!(app.bars[0].window_id.get(), Some(edp_win));
    assert_eq!(app.bars[1].monitor_name.as_deref(), Some("HDMI-A-1"));
    assert_eq!(app.bars[1].monitor_id, 1);
    assert_eq!(app.popup_bar, Some(0));

    let _ = app.update(Message::MonitorsSynced(
        vec![snap("HDMI-A-1", 1, 6, 60.0), snap("eDP-1", 0, 1, 144.0)],
        HashSet::from([1, 6]),
        None,
    ));
    assert_eq!(app.popup_bar, Some(1));

    let _ = app.update(Message::MonitorsSynced(
        vec![snap("HDMI-A-1", 1, 6, 60.0)],
        HashSet::from([6]),
        None,
    ));
    assert_eq!(app.bars.len(), 1);
    assert_eq!(app.bars[0].monitor_name.as_deref(), Some("HDMI-A-1"));
    assert!(app.popup.is_none());
    assert_eq!(app.popup_bar, None);
}

#[test]
fn transient_popup_never_binds_to_bar_while_opening_or_closing() {
    let mut app = test_app();
    app.config.monitor = None;
    let _ = app.update(Message::MonitorsSynced(
        vec![snap("eDP-1", 0, 1, 144.0), snap("HDMI-A-1", 1, 6, 60.0)],
        HashSet::from([1, 6]),
        None,
    ));
    app.bars[0].window_id.set(Some(iced::window::Id::unique()));

    let _ = app.update(Message::ToggleCalendar(0));
    let popup_id = app.popup.as_ref().expect("popup opened").id;
    assert!(!app.popup.as_ref().expect("popup").ready);

    let _ = app.view(popup_id);
    assert!(app.bars[1].window_id.get().is_none());

    let _ = app.update(Message::ClosePopup);
    assert!(app.closing_windows.contains(&popup_id));
    let _ = app.view(popup_id);
    assert!(app.bars[1].window_id.get().is_none());

    app.remove_id(popup_id);
    assert!(!app.closing_windows.contains(&popup_id));
}

#[test]
fn hyprsplit_module_alias_and_sync_update_bar_slots() {
    let cfg = BarConfig {
        left: vec!["hyprsplit".into()],
        monitor: None,
        ..Default::default()
    };
    let mut app = App::boot_with_config(ThemeConfig::fallback(), cfg, None);

    let hs = HyprsplitState {
        version: 1,
        count: 4,
        focused_monitor: "HDMI-A-1".into(),
        monitors: vec![HyprsplitMonitor {
            id: 1,
            slot: 2,
            name: "HDMI-A-1".into(),
            focused: true,
            range_start: 9,
            range_end: 12,
            active_local: 2,
            active_global: 10,
            workspaces: vec![HyprsplitWorkspace {
                local: 2,
                global: 10,
                windows: 1,
                active: true,
                occupied: true,
                urgent: false,
                persistent: true,
            }],
        }],
    };

    let _ = app.update(Message::MonitorsSynced(
        vec![snap("HDMI-A-1", 1, 10, 60.0)],
        HashSet::from([10]),
        Some(hs.clone()),
    ));
    assert!(app.hyprsplit_active);
    assert_eq!(app.bars.len(), 1);
    assert_eq!(app.bars[0].left.len(), 1);
    assert_eq!(app.bars[0].monitor_id, 2);
    assert_eq!(app.bars[0].workspaces_count, 4);

    let mut updated = hs;
    updated.count = 6;
    updated.monitors[0].slot = 0;
    let _ = app.update(Message::HyprsplitSynced(Some(updated)));
    assert_eq!(app.bars[0].monitor_id, 0);
    assert_eq!(app.bars[0].workspaces_count, 6);
}
