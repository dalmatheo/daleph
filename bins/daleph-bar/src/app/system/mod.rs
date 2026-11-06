mod audio;
mod bluetooth;
mod controls;

use super::state::{App, Popup, PopupContent};
use super::Message;
use crate::modules::system::{SystemFeedback, SystemMessage, SystemView};
use crate::modules::wifi::WifiMessage;
use iced::Task;
use std::future::Future;

impl App {
    pub(super) fn handle_system(&mut self, message: SystemMessage) -> Task<Message> {
        match message {
            SystemMessage::TogglePopup(bar_idx) => self.toggle_system_popup(bar_idx),
            SystemMessage::ClosePopup => self.close_popup(),
            SystemMessage::Snapshot(_)
            | SystemMessage::QuickSnapshot(_)
            | SystemMessage::BluetoothEvent(_)
            | SystemMessage::AudioEvent(_)
            | SystemMessage::NotificationsEvent(_)
            | SystemMessage::RefreshAudio
            | SystemMessage::BatteryUpdated(_)
            | SystemMessage::ActionDone(_)
            | SystemMessage::DismissFeedback => self.handle_system_state(message),
            SystemMessage::ShowDashboard
            | SystemMessage::ShowWifi
            | SystemMessage::ShowBluetooth
            | SystemMessage::ShowAudio
            | SystemMessage::ShowNotifications => self.handle_system_nav(message),
            msg => self.handle_system_controls(msg),
        }
    }

    fn handle_system_state(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::Snapshot(snap) => self.system.apply_snapshot(snap),
            SystemMessage::QuickSnapshot(snap) => self.system.apply_quick_snapshot(snap),
            SystemMessage::BluetoothEvent(status) => self.system.bluetooth = status,
            SystemMessage::AudioEvent(status) => self.system.apply_audio_event(status),
            SystemMessage::NotificationsEvent(mut status) => {
                if self.system.view == SystemView::Notifications {
                    let mut history = daleph_system::notifications::load_stored_history();
                    for item in &status.items {
                        if let Some(pos) = history.iter().position(|h| h.id == item.id) {
                            history[pos] = item.clone();
                        } else {
                            history.insert(0, item.clone());
                        }
                    }
                    status.items = history;
                }
                self.system.apply_notifications(status);
                return self.sync_toast_window();
            }
            SystemMessage::RefreshAudio => return audio::refresh_audio_task(),
            SystemMessage::BatteryUpdated(bat) => self.system.battery = bat,
            SystemMessage::ActionDone(result) => return self.handle_system_action_done(result),
            SystemMessage::DismissFeedback => self.system.feedback = None,
            _ => {}
        }
        Task::none()
    }

    fn handle_system_controls(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::BtTogglePower
            | SystemMessage::BtToggleDiscovery
            | SystemMessage::BtConnect(_)
            | SystemMessage::BtDisconnect(_)
            | SystemMessage::BtPairAndConnect(_)
            | SystemMessage::BtToggleTrust(_, _)
            | SystemMessage::BtRemove(_) => self.handle_system_bt(msg),
            SystemMessage::OutputVolumeChanged(_)
            | SystemMessage::OutputMuteToggle
            | SystemMessage::InputVolumeChanged(_)
            | SystemMessage::InputMuteToggle
            | SystemMessage::SelectAudioSink(_)
            | SystemMessage::SelectAudioSource(_)
            | SystemMessage::StreamVolumeChanged(_, _)
            | SystemMessage::StreamMuteToggle(_) => self.handle_system_audio(msg),
            other => self.handle_system_misc(other),
        }
    }

    fn toggle_system_popup(&mut self, bar_idx: usize) -> Task<Message> {
        let is_open_here = matches!(
            &self.popup,
            Some(Popup {
                content: PopupContent::System,
                ..
            })
        ) && self.popup_bar == Some(bar_idx);
        if is_open_here {
            self.close_popup()
        } else {
            self.open_system_popup(bar_idx)
        }
    }

    fn handle_system_action_done(&mut self, result: Result<String, String>) -> Task<Message> {
        self.system.busy = None;
        self.system.feedback = Some(match result {
            Ok(info) => SystemFeedback::Info(info),
            Err(err) => SystemFeedback::Error(err),
        });
        Task::perform(daleph_system::snapshot(), |snap| {
            Message::System(SystemMessage::Snapshot(snap))
        })
    }

    fn handle_system_nav(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::ShowDashboard => self.show_dashboard_view(),
            SystemMessage::ShowWifi => self.open_wifi_subview(),
            SystemMessage::ShowBluetooth => self.open_bluetooth_subview(),
            SystemMessage::ShowAudio => {
                self.system.view = SystemView::Audio;
                self.system.feedback = None;
                audio::refresh_audio_task()
            }
            SystemMessage::ShowNotifications => {
                self.system.view = SystemView::Notifications;
                self.system.feedback = None;
                let history = daleph_system::notifications::load_stored_history();
                let mut status = self.system.notifications.clone();
                status.items = history;
                self.system.apply_notifications(status);
                Task::perform(daleph_system::notifications::mark_all_read(), |_| {
                    Message::Noop
                })
            }
            _ => Task::none(),
        }
    }

    fn show_dashboard_view(&mut self) -> Task<Message> {
        let stop = (self.system.view == SystemView::Bluetooth && self.system.bluetooth.discovering)
            .then(|| self.stop_bt_discovery_task())
            .flatten();
        self.system.clear_transient();
        self.wifi.clear_transient();
        crate::app::trim_memory();
        stop.unwrap_or_else(Task::none)
    }

    fn open_bluetooth_subview(&mut self) -> Task<Message> {
        self.system.view = SystemView::Bluetooth;
        self.system.feedback = None;
        Task::perform(daleph_system::bluetooth::snapshot(), |st| {
            Message::System(SystemMessage::BluetoothEvent(st))
        })
    }

    fn open_wifi_subview(&mut self) -> Task<Message> {
        self.system.view = SystemView::Wifi;
        self.wifi.reset_for_open();
        self.wifi.scanning = self.wifi.networks.is_empty();
        let fast = Task::perform(daleph_wifi::scan_snapshot(false), |snap| {
            Message::Wifi(WifiMessage::Snapshot(snap))
        });
        let bg = Task::perform(daleph_wifi::scan_snapshot(true), |snap| {
            Message::Wifi(WifiMessage::Snapshot(snap))
        });
        Task::batch([fast, bg])
    }

    pub(super) fn sys_action<F>(&mut self, busy: Option<&str>, fut: F) -> Task<Message>
    where
        F: Future<Output = Result<String, String>> + Send + 'static,
    {
        if let Some(label) = busy {
            self.system.busy = Some(label.into());
            self.system.feedback = None;
        }
        Task::perform(fut, |res| Message::System(SystemMessage::ActionDone(res)))
    }
}
