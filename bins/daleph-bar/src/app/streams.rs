use super::state::{App, Popup, PopupContent};
use super::Message;
use crate::ipc;
use crate::modules::system::{SystemMessage, SystemView};
use crate::modules::wifi::WifiMessage;
use futures::stream::StreamExt;
use iced::Subscription;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio_stream::wrappers::UnboundedReceiverStream;

impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            Subscription::run(minute_stream),
            Subscription::run(hyprland_stream),
            Subscription::run(ipc_stream),
        ];
        if self.uses_tray() {
            subs.push(Subscription::run(tray_stream));
        }
        if self.uses_system() {
            self.push_system_subscriptions(&mut subs);
        }
        if let Some(popup) = &self.popup {
            push_popup_subscriptions(popup, &mut subs);
        }
        let is_anim =
            self.bars.iter().any(|b| b.anim.is_animating()) || self.popup_anim.is_animating();
        if is_anim {
            subs.push(iced::window::frames().map(Message::Frame));
        }
        if self.has_visible_animated_media() {
            subs.push(
                iced::time::every(Duration::from_millis(100))
                    .map(|_| Message::System(SystemMessage::NotifAnimTick)),
            );
        }
        Subscription::batch(subs)
    }

    fn push_system_subscriptions(&self, subs: &mut Vec<Subscription<Message>>) {
        subs.push(Subscription::run(wifi_stream));
        subs.push(Subscription::run(bluetooth_stream));
        if self.config.monitor_id == 0 {
            subs.push(Subscription::run(notifications_primary_stream));
        } else {
            subs.push(Subscription::run(notifications_secondary_stream));
        }
    }

    fn has_visible_animated_media(&self) -> bool {
        let in_toast = self.toast_window.is_some()
            && self
                .system
                .has_animated_media_in(self.system.notifications.visible_toasts());
        let in_panel = matches!(
            &self.popup,
            Some(Popup {
                content: PopupContent::System,
                ..
            })
        ) && self.system.view == SystemView::Notifications
            && self
                .system
                .has_animated_media_in(self.system.notifications.items.iter());
        in_toast || in_panel
    }
}

fn on_popup_event(
    event: iced::Event,
    _status: iced::event::Status,
    window: iced::window::Id,
) -> Option<Message> {
    if let iced::Event::Window(iced::window::Event::Unfocused) = event {
        Some(Message::WindowUnfocused(window))
    } else {
        None
    }
}

fn push_popup_subscriptions(popup: &Popup, subs: &mut Vec<Subscription<Message>>) {
    if matches!(popup.content, PopupContent::System) {
        subs.push(Subscription::run(audio_stream));
    }
    subs.push(iced::keyboard::on_key_press(|key, _modifiers| {
        if key == iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape) {
            Some(Message::EscapePressed)
        } else {
            None
        }
    }));
    subs.push(iced::event::listen_raw(on_popup_event));
}

fn hyprland_stream() -> impl futures::Stream<Item = Message> {
    UnboundedReceiverStream::new(daleph_hyprland::watch_filtered(
        daleph_hyprland::is_bar_event,
    ))
    .map(Message::Hyprland)
}

fn tray_stream() -> impl futures::Stream<Item = Message> {
    UnboundedReceiverStream::new(daleph_tray::spawn()).map(Message::Tray)
}

fn wifi_stream() -> impl futures::Stream<Item = Message> {
    UnboundedReceiverStream::new(daleph_wifi::watch())
        .map(|ev| Message::Wifi(WifiMessage::Event(ev)))
}

fn bluetooth_stream() -> impl futures::Stream<Item = Message> {
    UnboundedReceiverStream::new(daleph_system::bluetooth::watch())
        .map(|st| Message::System(SystemMessage::BluetoothEvent(st)))
}

fn audio_stream() -> impl futures::Stream<Item = Message> {
    UnboundedReceiverStream::new(daleph_system::audio::watch())
        .map(|st| Message::System(SystemMessage::AudioEvent(st)))
}

fn notifications_primary_stream() -> impl futures::Stream<Item = Message> {
    UnboundedReceiverStream::new(daleph_system::notifications::watch(true))
        .map(|st| Message::System(SystemMessage::NotificationsEvent(st)))
}

fn notifications_secondary_stream() -> impl futures::Stream<Item = Message> {
    UnboundedReceiverStream::new(daleph_system::notifications::watch(false))
        .map(|st| Message::System(SystemMessage::NotificationsEvent(st)))
}

fn minute_stream() -> impl futures::Stream<Item = Message> {
    futures::stream::unfold((), |()| async {
        tokio::time::sleep(until_next_minute()).await;
        Some((Message::Tick, ()))
    })
}

fn until_next_minute() -> Duration {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let into_minute = since_epoch.as_millis() % 60_000;
    Duration::from_millis(60_000 - into_minute as u64 + 20)
}

fn ipc_stream() -> impl futures::Stream<Item = Message> {
    futures::stream::unfold(IpcState::Init, |state| async move {
        match state {
            IpcState::Init => match ipc::bind() {
                Ok(listener) => Some((None, IpcState::Bound(listener))),
                Err(err) => {
                    eprintln!("daleph-bar: could not bind reload socket ({err})");
                    None
                }
            },
            IpcState::Bound(listener) => match ipc::accept_one(&listener).await {
                Ok(true) => Some((Some(Message::ReloadRequested), IpcState::Bound(listener))),
                Ok(false) | Err(_) => Some((None, IpcState::Bound(listener))),
            },
        }
    })
    .filter_map(futures::future::ready)
}

enum IpcState {
    Init,
    Bound(tokio::net::UnixListener),
}
