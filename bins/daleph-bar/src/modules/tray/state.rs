use daleph_tray::{Icon, Item, ItemUpdate, MenuEntry, Tray, TrayEvent};
use iced::widget::{image, svg};
use std::path::Path;

#[derive(Debug, Clone)]
pub(super) enum IconHandle {
    Raster(image::Handle),
    Vector { handle: svg::Handle, symbolic: bool },
}

#[derive(Debug)]
pub struct TrayEntry {
    pub item: Item,
    pub menu: Vec<MenuEntry>,
    pub(super) icon: Option<IconHandle>,
}

#[derive(Debug, Default)]
pub struct TrayState {
    entries: Vec<TrayEntry>,
    handle: Option<Tray>,
}

impl TrayState {
    pub fn apply(&mut self, event: &TrayEvent) {
        match event {
            TrayEvent::Connected(handle) => self.handle = Some(handle.clone()),
            TrayEvent::Added(item) => self.apply_added(item),
            TrayEvent::Updated { address, update } => self.apply_updated(address, update),
            TrayEvent::Removed(address) => {
                self.entries.retain(|entry| &entry.item.address != address);
            }
        }
    }

    fn apply_added(&mut self, item: &Item) {
        let prepared = prepare(&item.icon);
        let mut light_item = item.clone();
        light_item.icon = Icon::None;

        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| e.item.address == item.address)
        {
            if existing.item.menu_path != item.menu_path {
                existing.menu.clear();
            }
            existing.icon = prepared;
            existing.item = light_item;
        } else {
            self.entries.push(TrayEntry {
                icon: prepared,
                menu: Vec::new(),
                item: light_item,
            });
        }
    }

    fn apply_updated(&mut self, address: &str, update: &ItemUpdate) {
        let Some(entry) = self.entries.iter_mut().find(|e| e.item.address == address) else {
            return;
        };
        match update {
            ItemUpdate::Icon(icon) => entry.icon = prepare(icon),
            ItemUpdate::Title(title) => entry.item.title = title.clone(),
            ItemUpdate::Status(status) => entry.item.status = *status,
            ItemUpdate::MenuPath(path) => entry.item.menu_path = Some(path.clone()),
            ItemUpdate::Menu(menu) => entry.menu = menu.clone(),
        }
    }

    pub fn handle(&self) -> Option<Tray> {
        self.handle.clone()
    }

    pub fn entries(&self) -> &[TrayEntry] {
        &self.entries
    }

    pub fn entry(&self, address: &str) -> Option<&TrayEntry> {
        self.entries
            .iter()
            .find(|entry| entry.item.address == address)
    }
}

fn prepare(icon: &Icon) -> Option<IconHandle> {
    match icon {
        Icon::None => None,
        Icon::File(path) => Some(prepare_file_icon(path)),
        Icon::Rgba {
            width,
            height,
            pixels,
        } => Some(IconHandle::Raster(image::Handle::from_rgba(
            *width,
            *height,
            pixels.to_vec(),
        ))),
    }
}

fn prepare_file_icon(path: &Path) -> IconHandle {
    let is_svg = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"));
    if is_svg {
        let symbolic = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| stem.to_ascii_lowercase().ends_with("-symbolic"));
        IconHandle::Vector {
            handle: svg::Handle::from_path(path),
            symbolic,
        }
    } else {
        IconHandle::Raster(image::Handle::from_path(path))
    }
}
