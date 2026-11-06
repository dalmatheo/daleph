use super::state::{App, Popup, PopupContent};
use super::Message;
use daleph_tray::{Item, ItemUpdate, TrayEvent};
use iced::Task;

impl App {
    pub(super) fn reconcile_tray_popup(&mut self, event: &TrayEvent) -> Task<Message> {
        match event {
            TrayEvent::Removed(removed) => self.reconcile_tray_removed(removed),
            TrayEvent::Added(item) => self.reconcile_tray_added(item),
            TrayEvent::Updated {
                address,
                update: ItemUpdate::Menu(_),
            } => self.reconcile_tray_menu_updated(address),
            TrayEvent::Updated {
                address,
                update: ItemUpdate::MenuPath(new_path),
            } => {
                self.reconcile_tray_menu_path(address, new_path);
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn reconcile_tray_removed(&mut self, removed: &str) -> Task<Message> {
        for bar in &mut self.bars {
            bar.anim.clear_tray_items();
        }
        let owns_popup = matches!(
            &self.popup,
            Some(Popup { content: PopupContent::TrayMenu { address, .. }, .. })
                if address == removed
        );
        if owns_popup {
            return self.close_popup();
        }
        self.sync_popup_indicators();
        Task::none()
    }

    fn reconcile_tray_added(&mut self, item: &Item) -> Task<Message> {
        let mut should_close = false;
        if let Some(Popup {
            content: PopupContent::TrayMenu {
                address, menu_path, ..
            },
            ..
        }) = &mut self.popup
        {
            if address == &item.address {
                match &item.menu_path {
                    Some(new_path) => *menu_path = new_path.clone(),
                    None => should_close = true,
                }
            }
        }
        if should_close {
            self.close_popup()
        } else {
            Task::none()
        }
    }

    fn reconcile_tray_menu_updated(&mut self, updated: &str) -> Task<Message> {
        let mut should_close = false;
        if let Some(Popup {
            content: PopupContent::TrayMenu { address, path, .. },
            ..
        }) = &mut self.popup
        {
            if address == updated {
                match self.tray.entry(updated) {
                    Some(entry) if !entry.menu.is_empty() => {
                        while !path.is_empty()
                            && daleph_tray::entries_at(&entry.menu, path).is_empty()
                        {
                            path.pop();
                        }
                    }
                    _ => should_close = true,
                }
            }
        }
        if should_close {
            self.close_popup()
        } else {
            Task::none()
        }
    }

    fn reconcile_tray_menu_path(&mut self, updated: &str, new_path: &str) {
        if let Some(Popup {
            content: PopupContent::TrayMenu {
                address, menu_path, ..
            },
            ..
        }) = &mut self.popup
        {
            if address == updated {
                *menu_path = new_path.to_string();
            }
        }
    }
}
