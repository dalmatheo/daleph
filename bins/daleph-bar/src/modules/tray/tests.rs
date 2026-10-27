use super::*;
use daleph_tray::{Icon, Item, ItemUpdate, MenuEntry, MenuKind, Status, TrayEvent};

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

#[test]
fn duplicate_add_updates_in_place_without_losing_menu_or_order() {
    let mut state = TrayState::default();
    state.apply(&TrayEvent::Added(sample_item(":1.1", Some("/Menu"))));
    state.apply(&TrayEvent::Added(sample_item(":1.2", None)));
    state.apply(&TrayEvent::Updated {
        address: ":1.1".into(),
        update: ItemUpdate::Menu(vec![MenuEntry {
            id: 1,
            label: "Quit".into(),
            enabled: true,
            kind: MenuKind::Item,
            children: vec![],
        }]),
    });

    state.apply(&TrayEvent::Added(sample_item(":1.1", Some("/Menu"))));

    let addresses: Vec<&str> = state
        .entries()
        .iter()
        .map(|e| e.item.address.as_str())
        .collect();
    assert_eq!(addresses, vec![":1.1", ":1.2"]);
    assert_eq!(state.entry(":1.1").unwrap().menu.len(), 1);
}

#[test]
fn remove_drops_entry() {
    let mut state = TrayState::default();
    state.apply(&TrayEvent::Added(sample_item(":1.1", None)));
    state.apply(&TrayEvent::Removed(":1.1".into()));
    assert!(state.entries().is_empty());
}
