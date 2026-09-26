use super::menu::entries;
use super::types::{Item, ItemUpdate, Status, TrackedItem, TrayEvent};
use crate::icon::{self, Icon};
use crate::menu::MenuEntry;
use std::collections::HashMap;
use system_tray::client::{Client, Event, UpdateEvent};
use system_tray::item::{IconPixmap, Status as SniStatus, StatusNotifierItem};

pub(super) fn build_item(address: String, item: &StatusNotifierItem) -> Item {
    Item {
        address,
        id: item.id.clone(),
        title: item.title.clone(),
        status: status(item.status),
        icon: build_item_icon(item),
        item_is_menu: item.item_is_menu,
        menu_path: item.menu.clone(),
    }
}

pub(super) fn convert(
    client: &Client,
    event: Event,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    match event {
        Event::Add(address, item) => handle_add(address, &item, tracked),
        Event::Update(address, update) => handle_update(client, address, update, tracked),
        Event::Remove(address) => {
            tracked.remove(&address);
            vec![TrayEvent::Removed(address)]
        }
    }
}

fn handle_add(
    address: String,
    item: &StatusNotifierItem,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    let built = build_item(address.clone(), item);
    let entry = TrackedItem::from_item(item.icon_theme_path.clone(), &built, Vec::new());
    tracked.insert(address, entry);
    vec![TrayEvent::Added(built)]
}

fn handle_update(
    client: &Client,
    address: String,
    update: UpdateEvent,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    match update {
        UpdateEvent::Icon {
            icon_name,
            icon_pixmap,
        } => handle_icon_update(client, address, icon_name, icon_pixmap, tracked),
        UpdateEvent::AttentionIcon(_) => current_icon(client, &address)
            .map(|icon| emit_icon_update(address, icon, tracked))
            .unwrap_or_default(),
        UpdateEvent::Title(title) => emit_title_update(address, title, tracked),
        UpdateEvent::Status(new_status) => {
            emit_status_update(client, address, status(new_status), tracked)
        }
        UpdateEvent::MenuConnect(path) => emit_menu_path_update(address, path, tracked),
        UpdateEvent::Menu(menu) => emit_menu_update(address, entries(&menu.submenus), tracked),
        UpdateEvent::MenuDiff(_) => current_menu(client, &address)
            .map(|menu| emit_menu_update(address, menu, tracked))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn handle_icon_update(
    client: &Client,
    address: String,
    icon_name: Option<String>,
    icon_pixmap: Option<Vec<IconPixmap>>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    let icon = current_icon(client, &address).unwrap_or_else(|| {
        let theme_path = tracked.get(&address).and_then(|t| t.theme_path.as_deref());
        build_icon(icon_name.as_deref(), icon_pixmap.as_deref(), theme_path)
    });
    emit_icon_update(address, icon, tracked)
}

fn emit_title_update(
    address: String,
    title: Option<String>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    emit_if_changed(address, title, tracked, |s| &mut s.title, ItemUpdate::Title)
}

fn emit_if_changed<T: Clone + PartialEq>(
    address: String,
    value: T,
    tracked: &mut HashMap<String, TrackedItem>,
    slot: impl FnOnce(&mut TrackedItem) -> &mut T,
    wrap: impl FnOnce(T) -> ItemUpdate,
) -> Vec<TrayEvent> {
    if let Some(state) = tracked.get_mut(&address) {
        let field = slot(state);
        if *field == value {
            return Vec::new();
        }
        *field = value.clone();
    }
    vec![TrayEvent::Updated {
        address,
        update: wrap(value),
    }]
}

fn emit_icon_update(
    address: String,
    icon: Icon,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    emit_if_changed(address, icon, tracked, |s| &mut s.icon, ItemUpdate::Icon)
}

fn emit_menu_update(
    address: String,
    menu: Vec<MenuEntry>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    emit_if_changed(address, menu, tracked, |s| &mut s.menu, ItemUpdate::Menu)
}

fn emit_status_update(
    client: &Client,
    address: String,
    new_status: Status,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    let mut out = emit_if_changed(
        address.clone(),
        new_status,
        tracked,
        |s| &mut s.status,
        ItemUpdate::Status,
    );
    if let Some(icon) = current_icon(client, &address) {
        out.extend(emit_icon_update(address, icon, tracked));
    }
    out
}

fn emit_menu_path_update(
    address: String,
    path: String,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Vec<TrayEvent> {
    if let Some(state) = tracked.get_mut(&address) {
        if state.menu_path.as_deref() == Some(path.as_str()) {
            return Vec::new();
        }
        state.menu_path = Some(path.clone());
    }
    vec![TrayEvent::Updated {
        address,
        update: ItemUpdate::MenuPath(path),
    }]
}

fn build_item_icon(item: &StatusNotifierItem) -> Icon {
    let theme_path = item.icon_theme_path.as_deref();
    if item.status == SniStatus::NeedsAttention {
        let attention = build_icon(
            item.attention_icon_name.as_deref(),
            item.attention_icon_pixmap.as_deref(),
            theme_path,
        );
        if !matches!(attention, Icon::None) {
            return attention;
        }
    }

    let primary = build_icon(
        item.icon_name.as_deref(),
        item.icon_pixmap.as_deref(),
        theme_path,
    );
    if !matches!(primary, Icon::None) {
        return primary;
    }

    build_icon(
        item.attention_icon_name.as_deref(),
        item.attention_icon_pixmap.as_deref(),
        theme_path,
    )
}

fn current_menu(client: &Client, address: &str) -> Option<Vec<MenuEntry>> {
    let items = client.items();
    let guard = items
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard
        .get(address)
        .and_then(|(_, menu)| menu.as_ref())
        .map(|menu| entries(&menu.submenus))
}

fn current_icon(client: &Client, address: &str) -> Option<Icon> {
    let items = client.items();
    let guard = items
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.get(address).map(|(item, _)| build_item_icon(item))
}

fn build_icon(
    name: Option<&str>,
    pixmaps: Option<&[IconPixmap]>,
    theme_path: Option<&str>,
) -> Icon {
    let pixmaps: Vec<(i32, i32, &[u8])> = pixmaps
        .unwrap_or_default()
        .iter()
        .map(|pixmap| (pixmap.width, pixmap.height, pixmap.pixels.as_slice()))
        .collect();
    icon::build(name, &pixmaps, theme_path)
}

fn status(status: SniStatus) -> Status {
    match status {
        SniStatus::Passive => Status::Passive,
        SniStatus::NeedsAttention => Status::NeedsAttention,
        _ => Status::Active,
    }
}
