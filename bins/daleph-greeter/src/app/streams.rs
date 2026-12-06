use super::messages::{Message, ShortcutAction};
use iced::keyboard::{self, key::Named, Key};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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

pub(super) fn map_key_shortcut(key: Key, _mods: keyboard::Modifiers) -> Option<Message> {
    match key {
        Key::Named(Named::F2) => Some(Message::Shortcut(ShortcutAction::CycleLayout)),
        Key::Named(Named::F3) => Some(Message::Shortcut(ShortcutAction::CycleSession)),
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
