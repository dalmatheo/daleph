use super::messages::{LockKey, Message, ShortcutAction};
use super::state::GreeterApp;
use daleph_greeter_core::{decode_background_rgba, read_lock_indicators};
use iced::keyboard::{self, key::Named, Key};
use iced::{Subscription, Task};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

impl GreeterApp {
    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            Subscription::run(minute_stream),
            keyboard::on_key_press(map_key_shortcut),
        ];
        if self.lockout_until.is_some() {
            subs.push(Subscription::run(lockout_tick_stream));
        }
        Subscription::batch(subs)
    }
}

pub(super) fn spawn_decode_bg(path: PathBuf) -> Task<Message> {
    Task::perform(
        async move {
            let path_copy = path.clone();
            let decoded =
                tokio::task::spawn_blocking(move || decode_background_rgba(&path_copy, 2560, 1440))
                    .await
                    .ok()
                    .flatten();
            (path, decoded)
        },
        |(path, data)| Message::BackgroundDecoded(path, data),
    )
}

pub(super) fn minute_stream() -> impl futures::Stream<Item = Message> {
    futures::stream::unfold((), |()| async {
        tokio::time::sleep(until_next_minute()).await;
        Some((Message::Tick, ()))
    })
}

pub(super) fn lockout_tick_stream() -> impl futures::Stream<Item = Message> {
    futures::stream::unfold((), |()| async {
        tokio::time::sleep(Duration::from_millis(250)).await;
        Some((Message::LockoutTick, ()))
    })
}

pub(super) fn spawn_lock_poll() -> Task<Message> {
    Task::perform(
        async {
            tokio::time::sleep(Duration::from_millis(40)).await;
            read_lock_indicators()
        },
        Message::LockIndicatorsSynced,
    )
}

pub(super) fn map_key_shortcut(key: Key, _mods: keyboard::Modifiers) -> Option<Message> {
    match key {
        Key::Named(Named::CapsLock) => Some(Message::LockKeyToggled(LockKey::Caps)),
        Key::Named(Named::NumLock) => Some(Message::LockKeyToggled(LockKey::Num)),
        Key::Named(Named::F2) => Some(Message::Shortcut(ShortcutAction::CycleLayout)),
        Key::Named(Named::F3) => Some(Message::Shortcut(ShortcutAction::CycleSession)),
        Key::Named(Named::F4) => Some(Message::Shortcut(ShortcutAction::Fingerprint)),
        Key::Named(Named::F5) => Some(Message::Shortcut(ShortcutAction::CycleBackground)),
        Key::Named(Named::Escape) => Some(Message::Shortcut(ShortcutAction::Escape)),
        _ => None,
    }
}

fn until_next_minute() -> Duration {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let into_min = since_epoch.as_millis() % 60_000;
    Duration::from_millis(60_000 - into_min as u64 + 25)
}
