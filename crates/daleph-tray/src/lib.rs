mod client;
mod icon;
mod menu;

pub use client::{spawn, Error, Item, ItemUpdate, Status, Tray, TrayEvent};
pub use icon::{resolve_icon_name, Icon};
pub use menu::{
    entries_at, find_entry, has_any_submenu, has_any_toggle, longest_label, max_level_height,
    MenuEntry, MenuKind,
};
