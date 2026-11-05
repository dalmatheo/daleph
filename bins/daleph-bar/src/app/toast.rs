use super::state::{App, Popup, PopupContent, ToastOverlay};
use super::{sleep_ms, Message};
use crate::modules::system;
use crate::ui;
use iced::Task;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings};

impl App {
    pub(super) fn mark_toast_ready(&mut self, id: iced::window::Id) -> Task<Message> {
        if let Some(tw) = self.toast_window.as_mut().filter(|tw| tw.id == id) {
            tw.ready = true;
        }
        Task::none()
    }

    pub(super) fn sync_toast_window(&mut self) -> Task<Message> {
        if !self.should_show_toasts() {
            return self.close_toast_window();
        }
        let desired_size = system::toast_overlay_size(&self.theme, &self.system.notifications);
        if let Some(tw) = &mut self.toast_window {
            if tw.size == desired_size {
                return Task::none();
            }
            tw.size = desired_size;
            return Task::done(Message::SizeChange {
                id: tw.id,
                size: desired_size,
            });
        }
        self.spawn_toast_window(desired_size)
    }

    fn should_show_toasts(&self) -> bool {
        let cc_open = matches!(
            &self.popup,
            Some(Popup {
                content: PopupContent::System,
                ..
            })
        );
        self.system.notifications.is_primary_host
            && !self.system.notifications.dnd
            && !cc_open
            && !self.system.notifications.visible_toasts().is_empty()
    }

    fn close_toast_window(&mut self) -> Task<Message> {
        let Some(tw) = self.toast_window.take() else {
            return Task::none();
        };
        self.closing_windows.insert(tw.id);
        Task::batch([
            Task::done(Message::RemoveWindow(tw.id)),
            Task::perform(sleep_ms(200), |_| Message::TrimMemory),
        ])
    }

    fn spawn_toast_window(&mut self, desired_size: (u32, u32)) -> Task<Message> {
        let mut tasks = Vec::new();
        if let Some(old) = self.toast_window.take() {
            self.closing_windows.insert(old.id);
            tasks.push(Task::done(Message::RemoveWindow(old.id)));
        }
        let id = iced::window::Id::unique();
        let top = self.bar_height() as i32 + ui::popup_gap(&self.theme);
        let right = self.theme.metrics.padding as i32;
        self.toast_window = Some(ToastOverlay {
            id,
            size: desired_size,
            ready: false,
        });

        tasks.push(Task::done(Message::NewLayerShell {
            settings: toast_layer_settings(desired_size, top, right),
            id,
        }));
        tasks.push(Task::perform(sleep_ms(8), move |_| Message::ToastReady(id)));
        Task::batch(tasks)
    }
}

fn toast_layer_settings(size: (u32, u32), top: i32, right: i32) -> NewLayerShellSettings {
    NewLayerShellSettings {
        size: Some(size),
        layer: Layer::Overlay,
        anchor: Anchor::Top | Anchor::Right,
        exclusive_zone: Some(-1),
        margin: Some((top, right, 0, 0)),
        keyboard_interactivity: KeyboardInteractivity::None,
        ..Default::default()
    }
}
