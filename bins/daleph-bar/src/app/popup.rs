use super::state::{App, Popup, PopupAlign, PopupContent};
use super::{sleep_ms, Message};
use crate::animation::{AnimId, Easing, OPEN_INDICATOR_DURATION};
use crate::modules::system::{self, SystemMessage};
use crate::ui;
use iced::Task;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings};

impl App {
    pub(super) fn handle_escape(&mut self) -> Task<Message> {
        match &self.popup {
            Some(Popup {
                content: PopupContent::System,
                ..
            }) => {
                if self.system.handle_escape(&mut self.wifi) {
                    self.close_popup()
                } else {
                    Task::none()
                }
            }
            Some(_) => self.close_popup(),
            None => Task::none(),
        }
    }

    pub(super) fn handle_close_popup(&mut self) -> Task<Message> {
        for bar in &mut self.bars {
            bar.anim.fade_out_bar_hovers();
        }
        self.close_popup()
    }

    pub(super) fn mark_popup_ready(&mut self, id: iced::window::Id) -> Task<Message> {
        if let Some(popup) = self.popup.as_mut().filter(|popup| popup.id == id) {
            popup.ready = true;
        }
        Task::none()
    }

    pub(super) fn open_popup(
        &mut self,
        bar_idx: usize,
        content: PopupContent,
        panel_size: (u32, u32),
        align: PopupAlign,
    ) -> Task<Message> {
        let close = self.close_popup();
        let id = iced::window::Id::unique();
        self.popup = Some(Popup {
            id,
            content,
            ready: false,
        });
        self.popup_bar = Some(bar_idx);
        self.sync_popup_indicators();
        let spawn = self.spawn_popup_surface(id, panel_size, align);
        Task::batch([close, spawn])
    }

    fn spawn_popup_surface(
        &self,
        id: iced::window::Id,
        panel_size: (u32, u32),
        align: PopupAlign,
    ) -> Task<Message> {
        let bar_h = self.bar_height() as i32;
        let top_margin = bar_h + ui::popup_gap(&self.theme);
        let right_pad = self.theme.metrics.padding as i32;
        Task::batch([
            spawn_layer(
                id,
                panel_layer_settings(panel_size, align, top_margin, right_pad),
            ),
            Task::perform(sleep_ms(8), move |_| Message::PopupReady(id)),
        ])
    }

    pub(super) fn open_system_popup(&mut self, bar_idx: usize) -> Task<Message> {
        self.system.reset_for_open();
        self.wifi.reset_for_open();
        let open = self.open_popup(
            bar_idx,
            PopupContent::System,
            system::popup_size(&self.theme),
            PopupAlign::Right,
        );
        let hide_toasts = self.sync_toast_window();
        let quick = Task::perform(daleph_system::quick_snapshot(), |snap| {
            Message::System(SystemMessage::QuickSnapshot(snap))
        });
        Task::batch([open, hide_toasts, quick])
    }

    pub(super) fn close_popup(&mut self) -> Task<Message> {
        self.popup_anim.clear_popup();
        self.popup_bar = None;
        let stop_bt_scan = self.stop_bt_discovery_if_system_open();

        let mut tasks = Vec::new();
        if let Some(popup) = self.popup.take() {
            self.closing_windows.insert(popup.id);
            tasks.push(Task::done(Message::RemoveWindow(popup.id)));
            self.wifi.clear_transient();
            self.system.clear_transient();
            tasks.push(Task::perform(sleep_ms(250), |_| Message::TrimMemory));
        }
        if let Some(stop) = stop_bt_scan {
            tasks.push(stop);
        }
        self.sync_popup_indicators();
        tasks.push(self.sync_toast_window());
        Task::batch(tasks)
    }

    fn stop_bt_discovery_if_system_open(&self) -> Option<Task<Message>> {
        let is_system = matches!(
            &self.popup,
            Some(Popup {
                content: PopupContent::System,
                ..
            })
        );
        if !is_system || !self.system.bluetooth.discovering {
            return None;
        }
        self.stop_bt_discovery_task()
    }

    pub(super) fn stop_bt_discovery_task(&self) -> Option<Task<Message>> {
        self.system.bluetooth.adapter_path.clone().map(|adapter| {
            Task::perform(
                daleph_system::bluetooth::set_discovering(adapter, false),
                |_| Message::Noop,
            )
        })
    }

    pub(super) fn sync_popup_indicators(&mut self) {
        let open_addr = match &self.popup {
            Some(Popup {
                content: PopupContent::TrayMenu { address, .. },
                ..
            }) => Some(address.as_str()),
            _ => None,
        };
        for (idx, bar) in self.bars.iter_mut().enumerate() {
            let is_this = self.popup_bar == Some(idx);
            let cal = is_this
                && matches!(
                    self.popup.as_ref().map(|p| &p.content),
                    Some(PopupContent::Calendar(_))
                );
            let sys = is_this
                && matches!(
                    self.popup.as_ref().map(|p| &p.content),
                    Some(PopupContent::System)
                );
            set_bar_anim_indicator(bar, AnimId::ClockOpen, cal);
            set_bar_anim_indicator(bar, AnimId::SystemOpen, sys);
            for (t_idx, entry) in self.tray.entries().iter().enumerate() {
                let tray_open = is_this && open_addr == Some(entry.item.address.as_str());
                set_bar_anim_indicator(bar, AnimId::TrayOpen(t_idx as u32), tray_open);
            }
        }
    }
}

fn set_bar_anim_indicator(bar: &mut super::bar::BarState, id: AnimId, active: bool) {
    bar.anim.set(
        id,
        if active { 1.0 } else { 0.0 },
        OPEN_INDICATOR_DURATION,
        Easing::Smoothstep,
    );
}

fn spawn_layer(id: iced::window::Id, settings: NewLayerShellSettings) -> Task<Message> {
    Task::done(Message::NewLayerShell { settings, id })
}

fn panel_layer_settings(
    panel_size: (u32, u32),
    align: PopupAlign,
    top_margin: i32,
    right_pad: i32,
) -> NewLayerShellSettings {
    let (anchor, right_margin) = match align {
        PopupAlign::Center => (Anchor::Top, 0),
        PopupAlign::Right => (Anchor::Top | Anchor::Right, right_pad),
    };
    NewLayerShellSettings {
        size: Some(panel_size),
        layer: Layer::Overlay,
        anchor,
        exclusive_zone: Some(-1),
        margin: Some((top_margin, right_margin, 0, 0)),
        keyboard_interactivity: KeyboardInteractivity::OnDemand,
        ..Default::default()
    }
}
