pub mod audio;
pub mod battery;
pub mod bluetooth;
pub mod brightness;
pub mod notifications;
pub mod power;

pub use audio::{AudioDevice, AudioStatus, AudioStream};
pub use battery::BatteryStatus;
pub use bluetooth::{BluetoothDevice, BluetoothStatus};
pub use brightness::{BrightnessStatus, KeyboardBacklightStatus};
pub use notifications::{
    NotificationAction, NotificationItem, NotificationMedia, NotificationUrgency,
    NotificationsStatus,
};
pub use power::PowerAction;

use tokio::sync::Mutex;
use zbus::Connection;

pub(crate) async fn system_bus() -> Result<Connection, String> {
    static BUS: Mutex<Option<Connection>> = Mutex::const_new(None);
    let mut guard = BUS.lock().await;
    if let Some(conn) = guard.as_ref() {
        if !conn.is_closed() {
            return Ok(conn.clone());
        }
    }
    let conn = Connection::system().await.map_err(|e| e.to_string())?;
    *guard = Some(conn.clone());
    Ok(conn)
}

pub(crate) async fn session_bus() -> Result<Connection, String> {
    static BUS: Mutex<Option<Connection>> = Mutex::const_new(None);
    let mut guard = BUS.lock().await;
    if let Some(conn) = guard.as_ref() {
        if !conn.is_closed() {
            return Ok(conn.clone());
        }
    }
    let conn = Connection::session().await.map_err(|e| e.to_string())?;
    *guard = Some(conn.clone());
    Ok(conn)
}

#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub bluetooth: BluetoothStatus,
    pub audio: AudioStatus,
    pub brightness: BrightnessStatus,
    pub keyboard_backlight: KeyboardBacklightStatus,
    pub battery: Option<BatteryStatus>,
}

#[derive(Debug, Clone, Default)]
pub struct QuickSnapshot {
    pub audio: AudioStatus,
    pub brightness: BrightnessStatus,
    pub keyboard_backlight: KeyboardBacklightStatus,
    pub battery: Option<BatteryStatus>,
}

pub async fn snapshot() -> SystemSnapshot {
    let (bluetooth, audio, brightness, keyboard_backlight, battery) = tokio::join!(
        bluetooth::snapshot(),
        audio::snapshot(),
        brightness::snapshot(),
        brightness::snapshot_keyboard(),
        battery::snapshot(),
    );
    SystemSnapshot {
        bluetooth,
        audio,
        brightness,
        keyboard_backlight,
        battery,
    }
}

pub async fn quick_snapshot() -> QuickSnapshot {
    let (audio, brightness, keyboard_backlight, battery) = tokio::join!(
        audio::snapshot(),
        brightness::snapshot(),
        brightness::snapshot_keyboard(),
        battery::snapshot(),
    );
    QuickSnapshot {
        audio,
        brightness,
        keyboard_backlight,
        battery,
    }
}
