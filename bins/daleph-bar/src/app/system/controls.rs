use crate::app::state::App;
use crate::app::Message;
use crate::modules::system::SystemMessage;
use daleph_system::notifications as notif;
use iced::Task;
use std::future::Future;
use std::time::Instant;

impl App {
    pub(super) fn handle_system_misc(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::BrightnessChanged(_)
            | SystemMessage::KeyboardBacklightChanged(_)
            | SystemMessage::KeyboardBacklightToggle => self.handle_system_brightness(msg),
            SystemMessage::ToggleDnd
            | SystemMessage::DismissToast(_)
            | SystemMessage::DismissNotification(_)
            | SystemMessage::DismissAllNotifications
            | SystemMessage::InvokeNotification(_, _)
            | SystemMessage::NotifAnimTick => self.handle_system_notifications(msg),
            SystemMessage::RequestPower(_)
            | SystemMessage::ConfirmPower(_)
            | SystemMessage::CancelPower => self.handle_system_power(msg),
            _ => Task::none(),
        }
    }

    fn handle_system_brightness(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::BrightnessChanged(percent) => self.set_screen_brightness(percent),
            SystemMessage::KeyboardBacklightChanged(level) => self.set_keyboard_backlight(level),
            SystemMessage::KeyboardBacklightToggle => {
                let max = self.system.keyboard_backlight.max;
                if max == 0 {
                    return Task::none();
                }
                let target = if self.system.keyboard_backlight.current > 0 {
                    0
                } else {
                    max
                };
                self.set_keyboard_backlight(target)
            }
            _ => Task::none(),
        }
    }

    fn set_screen_brightness(&mut self, percent: f32) -> Task<Message> {
        let clamped = percent.clamp(5.0, 100.0).round();
        if (self.system.brightness.percent.round() - clamped).abs() < 0.5 {
            return Task::none();
        }
        self.system.brightness.percent = clamped;
        self.system.last_brightness_edit = Some(Instant::now());
        let Some(device) = self.system.brightness.device.clone() else {
            return Task::none();
        };
        let max = self.system.brightness.max;
        Task::perform(
            daleph_system::brightness::set_percent(device, max, clamped),
            |_| Message::Noop,
        )
    }

    fn set_keyboard_backlight(&mut self, level: u32) -> Task<Message> {
        let max = self.system.keyboard_backlight.max;
        let clamped = level.min(max);
        if self.system.keyboard_backlight.current == clamped {
            return Task::none();
        }
        self.system.keyboard_backlight.current = clamped;
        self.system.last_brightness_edit = Some(Instant::now());
        let Some(device) = self.system.keyboard_backlight.device.clone() else {
            return Task::none();
        };
        Task::perform(
            daleph_system::brightness::set_keyboard_level(device, max, clamped),
            |_| Message::Noop,
        )
    }

    fn handle_system_notifications(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::ToggleDnd => self.toggle_dnd(),
            SystemMessage::DismissToast(id) => {
                self.mark_toast_read(id);
                self.sync_toasts_and_run(notif::dismiss_toast(id))
            }
            SystemMessage::DismissNotification(id) => {
                self.system.notifications.items.retain(|n| n.id != id);
                self.sync_toasts_and_run(notif::dismiss(id))
            }
            SystemMessage::DismissAllNotifications => {
                self.system.notifications.items.clear();
                self.sync_toasts_and_run(notif::dismiss_all())
            }
            SystemMessage::InvokeNotification(id, key) => {
                self.mark_toast_read(id);
                self.sync_toasts_and_run(notif::invoke_action(id, key))
            }
            SystemMessage::NotifAnimTick => {
                self.system.notif_anim_tick = self.system.notif_anim_tick.wrapping_add(1);
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn toggle_dnd(&mut self) -> Task<Message> {
        let target = !self.system.notifications.dnd;
        self.system.notifications.dnd = target;
        if target {
            self.system
                .notifications
                .items
                .iter_mut()
                .for_each(|i| i.toast_visible = false);
        }
        self.sync_toasts_and_run(notif::set_dnd(target))
    }

    fn mark_toast_read(&mut self, id: u32) {
        if let Some(item) = self
            .system
            .notifications
            .items
            .iter_mut()
            .find(|n| n.id == id)
        {
            item.toast_visible = false;
            item.read = true;
        }
    }

    fn sync_toasts_and_run<F, T>(&mut self, fut: F) -> Task<Message>
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        Task::batch([
            self.sync_toast_window(),
            Task::perform(fut, |_| Message::Noop),
        ])
    }

    fn handle_system_power(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::RequestPower(action) if action.needs_confirmation() => {
                self.system.pending_power = Some(action);
                Task::none()
            }
            SystemMessage::RequestPower(action) | SystemMessage::ConfirmPower(action) => {
                self.system.pending_power = None;
                let close = self.close_popup();
                let run = Task::perform(daleph_system::power::execute(action), |_| Message::Noop);
                Task::batch([close, run])
            }
            SystemMessage::CancelPower => {
                self.system.pending_power = None;
                Task::none()
            }
            _ => Task::none(),
        }
    }
}
