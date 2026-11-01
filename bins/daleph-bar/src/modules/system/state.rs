use super::super::wifi::WifiState;
use super::media::{load_notif_media, NotifMediaHandle};
use super::messages::{SystemFeedback, SystemView};
use daleph_system::{
    AudioStatus, BatteryStatus, BluetoothStatus, BrightnessStatus, KeyboardBacklightStatus,
    NotificationItem, NotificationMedia, NotificationsStatus, PowerAction, QuickSnapshot,
    SystemSnapshot,
};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

#[derive(Debug, Default)]
pub struct SystemState {
    pub bluetooth: BluetoothStatus,
    pub audio: AudioStatus,
    pub brightness: BrightnessStatus,
    pub keyboard_backlight: KeyboardBacklightStatus,
    pub battery: Option<BatteryStatus>,
    pub notifications: NotificationsStatus,
    pub notif_media: HashMap<NotificationMedia, Option<NotifMediaHandle>>,
    pub notif_anim_tick: u64,
    pub view: SystemView,
    pub pending_power: Option<PowerAction>,
    pub busy: Option<String>,
    pub feedback: Option<SystemFeedback>,
    pub last_audio_edit: Option<Instant>,
    pub last_brightness_edit: Option<Instant>,
}

impl SystemState {
    pub fn apply_notifications(&mut self, status: NotificationsStatus) {
        let mut active_keys: HashSet<NotificationMedia> = HashSet::new();
        for item in &status.items {
            for m in [&item.app_icon, &item.icon, &item.body_image]
                .into_iter()
                .flatten()
            {
                active_keys.insert(m.clone());
                if !self.notif_media.contains_key(m) {
                    let loaded = load_notif_media(m);
                    self.notif_media.insert(m.clone(), loaded);
                }
            }
        }
        self.notif_media.retain(|k, _| active_keys.contains(k));
        if self.notif_media.capacity() > self.notif_media.len().saturating_mul(2).max(16) {
            self.notif_media.shrink_to_fit();
        }
        self.notifications = status;
    }

    pub fn has_animated_media_in<'a>(
        &self,
        items: impl IntoIterator<Item = &'a NotificationItem>,
    ) -> bool {
        items.into_iter().any(|item| {
            [&item.app_icon, &item.icon, &item.body_image]
                .into_iter()
                .flatten()
                .any(|m| {
                    matches!(
                        self.notif_media.get(m),
                        Some(Some(NotifMediaHandle::Animated { .. }))
                    )
                })
        })
    }

    pub fn apply_snapshot(&mut self, snap: SystemSnapshot) {
        self.bluetooth = snap.bluetooth;
        self.apply_audio_event(snap.audio);
        self.brightness = snap.brightness;
        self.keyboard_backlight = snap.keyboard_backlight;
        self.battery = snap.battery;
        if self.view == SystemView::Dashboard {
            self.prune_subview_cache();
        }
    }

    fn prune_subview_cache(&mut self) {
        self.bluetooth.devices.clear();
        self.bluetooth.devices.shrink_to_fit();
        self.audio.sinks.retain(|s| s.is_default);
        self.audio.sinks.shrink_to_fit();
        self.audio.sources.retain(|s| s.is_default);
        self.audio.sources.shrink_to_fit();
        self.audio.streams.clear();
        self.audio.streams.shrink_to_fit();
    }

    pub fn apply_quick_snapshot(&mut self, snap: QuickSnapshot) {
        self.apply_audio_event(snap.audio);
        let dragging_brightness = self
            .last_brightness_edit
            .is_some_and(|t| t.elapsed() < Duration::from_millis(350));
        if !dragging_brightness {
            self.brightness = snap.brightness;
            self.keyboard_backlight = snap.keyboard_backlight;
        }
        self.battery = snap.battery;
    }

    pub fn apply_audio_event(&mut self, mut incoming: AudioStatus) {
        let dragging_recently = self
            .last_audio_edit
            .is_some_and(|t| t.elapsed() < Duration::from_millis(350));
        if dragging_recently && self.audio.available && incoming.available {
            incoming.output_volume = self.audio.output_volume;
            incoming.output_muted = self.audio.output_muted;
            incoming.input_volume = self.audio.input_volume;
            incoming.input_muted = self.audio.input_muted;
            for stream in &mut incoming.streams {
                if let Some(prev) = self.audio.streams.iter().find(|s| s.id == stream.id) {
                    stream.volume = prev.volume;
                    stream.muted = prev.muted;
                }
            }
        }
        self.audio = incoming;
    }

    pub fn reset_for_open(&mut self) {
        self.view = SystemView::Dashboard;
        self.pending_power = None;
        self.feedback = None;
    }

    pub fn clear_transient(&mut self) {
        self.prune_subview_cache();
        self.notifications.items.retain(|n| n.toast_visible);
        self.notifications.items.shrink_to_fit();
        let active_keys: HashSet<NotificationMedia> = self
            .notifications
            .items
            .iter()
            .flat_map(|item| [&item.app_icon, &item.icon, &item.body_image])
            .flatten()
            .cloned()
            .collect();
        self.notif_media.retain(|k, _| active_keys.contains(k));
        self.notif_media.shrink_to_fit();
        self.feedback = None;
        self.pending_power = None;
        self.view = SystemView::Dashboard;
    }

    pub fn handle_escape(&mut self, wifi: &mut WifiState) -> bool {
        if self.pending_power.is_some() {
            self.pending_power = None;
            return false;
        }
        match self.view {
            SystemView::Dashboard => true,
            SystemView::Wifi => {
                if wifi.handle_escape() {
                    self.view = SystemView::Dashboard;
                }
                false
            }
            SystemView::Bluetooth | SystemView::Audio | SystemView::Notifications => {
                self.view = SystemView::Dashboard;
                false
            }
        }
    }
}
