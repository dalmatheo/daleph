use super::Tray;
use crate::icon::Icon;
use crate::menu::MenuEntry;

pub type Error = system_tray::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Passive,
    Active,
    NeedsAttention,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub address: String,
    pub id: String,
    pub title: Option<String>,
    pub status: Status,
    pub icon: Icon,
    pub item_is_menu: bool,
    pub menu_path: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ItemUpdate {
    Icon(Icon),
    Title(Option<String>),
    Status(Status),
    MenuPath(String),
    Menu(Vec<MenuEntry>),
}

#[derive(Debug, Clone)]
pub enum TrayEvent {
    Connected(Tray),
    Added(Item),
    Updated { address: String, update: ItemUpdate },
    Removed(String),
}

pub(super) struct TrackedItem {
    pub theme_path: Option<String>,
    pub icon: Icon,
    pub title: Option<String>,
    pub status: Status,
    pub menu_path: Option<String>,
    pub menu: Vec<MenuEntry>,
}

impl TrackedItem {
    pub(super) fn from_item(
        theme_path: Option<String>,
        built: &Item,
        menu: Vec<MenuEntry>,
    ) -> Self {
        Self {
            theme_path,
            icon: built.icon.clone(),
            title: built.title.clone(),
            status: built.status,
            menu_path: built.menu_path.clone(),
            menu,
        }
    }
}
