use super::state::{App, Popup, PopupAlign, PopupContent};
use super::{sleep_ms, Message};
use crate::modules::tray::menu_popup_size;
use iced::Task;
use std::time::Duration;

impl App {
    pub(super) fn handle_tray(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tray(event) => {
                self.tray.apply(&event);
                self.reconcile_tray_popup(&event)
            }
            Message::TrayActivate(address) => self.activate_tray(address),
            Message::TraySecondary(address) => self.secondary_tray(address),
            Message::TrayContextMenu(bar_idx, address) => self.request_tray_menu(bar_idx, address),
            Message::TrayOpenMenu(bar_idx, address) => self.open_tray_menu(bar_idx, address),
            Message::TrayMenuClick(id) => self.click_tray_menu(id),
            Message::TrayMenuBack => self.pop_tray_submenu(),
            _ => Task::none(),
        }
    }

    fn activate_tray(&mut self, address: String) -> Task<Message> {
        let (Some(handle), Some(entry)) = (self.tray.handle(), self.tray.entry(&address)) else {
            return Task::none();
        };
        if entry.item.item_is_menu {
            return self.request_tray_menu(0, address);
        }
        self.tray_task(
            "activate",
            async move { handle.activate(&address, 0, 0).await },
        )
    }

    fn secondary_tray(&self, address: String) -> Task<Message> {
        let Some(handle) = self.tray.handle() else {
            return Task::none();
        };
        self.tray_task("secondary activate", async move {
            handle.secondary_activate(&address, 0, 0).await
        })
    }

    fn request_tray_menu(&mut self, bar_idx: usize, address: String) -> Task<Message> {
        if self.is_tray_menu_open(&address) && self.popup_bar == Some(bar_idx) {
            return self.close_popup();
        }
        let (Some(handle), Some(entry)) = (self.tray.handle(), self.tray.entry(&address)) else {
            return Task::none();
        };
        let Some(menu_path) = entry.item.menu_path.clone() else {
            return Task::none();
        };
        if !entry.menu.is_empty() {
            return self.open_cached_and_refresh_tray_menu(bar_idx, handle, address, menu_path);
        }
        fetch_uncached_tray_menu(bar_idx, handle, address, menu_path)
    }

    fn is_tray_menu_open(&self, target: &str) -> bool {
        matches!(
            &self.popup,
            Some(Popup { content: PopupContent::TrayMenu { address, .. }, .. })
                if address == target
        )
    }

    fn open_cached_and_refresh_tray_menu(
        &mut self,
        bar_idx: usize,
        handle: daleph_tray::Tray,
        address: String,
        menu_path: String,
    ) -> Task<Message> {
        let open = self.open_tray_menu(bar_idx, address.clone());
        let refresh = Task::perform(
            async move {
                let _ = handle.about_to_show(&address, &menu_path, 0).await;
            },
            |()| Message::Noop,
        );
        Task::batch([open, refresh])
    }

    pub(super) fn open_tray_menu(&mut self, bar_idx: usize, address: String) -> Task<Message> {
        let Some(entry) = self.tray.entry(&address) else {
            return Task::none();
        };
        let Some(menu_path) = entry.item.menu_path.clone() else {
            return Task::none();
        };
        if entry.menu.is_empty() {
            return Task::none();
        }
        let size = menu_popup_size(&self.theme, &entry.menu);
        let content = PopupContent::TrayMenu {
            address,
            menu_path,
            path: Vec::new(),
        };
        self.open_popup(bar_idx, content, size, PopupAlign::Right)
    }

    fn click_tray_menu(&mut self, id: i32) -> Task<Message> {
        let Some((address, menu_path, has_children)) = self.resolve_tray_click(id) else {
            return Task::none();
        };
        let Some(handle) = self.tray.handle() else {
            return Task::none();
        };
        if has_children {
            return self.tray_task("submenu", async move {
                handle
                    .about_to_show(&address, &menu_path, id)
                    .await
                    .map(|_| ())
            });
        }
        let close = self.close_popup();
        let activate = self.tray_task("menu item", async move {
            handle.activate_menu_item(&address, &menu_path, id).await
        });
        Task::batch([activate, close])
    }

    fn resolve_tray_click(&mut self, id: i32) -> Option<(String, String, bool)> {
        let Some(Popup {
            content:
                PopupContent::TrayMenu {
                    address,
                    menu_path,
                    path,
                },
            ..
        }) = &mut self.popup
        else {
            return None;
        };
        let entry = self.tray.entry(address)?;
        let clicked = daleph_tray::find_entry(&entry.menu, path, id)?;
        let has_children = clicked.has_children();
        if has_children {
            path.push(id);
        }
        Some((address.clone(), menu_path.clone(), has_children))
    }

    fn pop_tray_submenu(&mut self) -> Task<Message> {
        if let Some(Popup {
            content: PopupContent::TrayMenu { path, .. },
            ..
        }) = &mut self.popup
        {
            path.pop();
        }
        Task::none()
    }

    fn tray_task<F>(&self, what: &'static str, request: F) -> Task<Message>
    where
        F: std::future::Future<Output = Result<(), daleph_tray::Error>> + Send + 'static,
    {
        Task::perform(request, move |result| {
            if let Err(err) = result {
                eprintln!("daleph-bar: tray {what} failed ({err})");
            }
            Message::Noop
        })
    }
}

fn fetch_uncached_tray_menu(
    bar_idx: usize,
    handle: daleph_tray::Tray,
    address: String,
    menu_path: String,
) -> Task<Message> {
    Task::perform(
        async move {
            let _ = tokio::time::timeout(
                Duration::from_millis(80),
                handle.about_to_show(&address, &menu_path, 0),
            )
            .await;
            sleep_ms(45).await;
            address
        },
        move |addr| Message::TrayOpenMenu(bar_idx, addr),
    )
}
