use daleph_system::{
    AudioStatus, BatteryStatus, BluetoothStatus, NotificationsStatus, PowerAction, QuickSnapshot,
    SystemSnapshot,
};

#[derive(Debug, Clone)]
pub enum SystemMessage {
    TogglePopup(usize),
    ClosePopup,
    Snapshot(SystemSnapshot),
    QuickSnapshot(QuickSnapshot),
    BluetoothEvent(BluetoothStatus),
    AudioEvent(AudioStatus),
    NotificationsEvent(NotificationsStatus),
    BatteryUpdated(Option<BatteryStatus>),

    ShowDashboard,
    ShowWifi,
    ShowBluetooth,
    ShowAudio,
    ShowNotifications,

    BtTogglePower,
    BtToggleDiscovery,
    BtConnect(String),
    BtDisconnect(String),
    BtPairAndConnect(String),
    BtToggleTrust(String, bool),
    BtRemove(String),

    RefreshAudio,
    OutputVolumeChanged(f32),
    OutputMuteToggle,
    InputVolumeChanged(f32),
    InputMuteToggle,
    SelectAudioSink(u32),
    SelectAudioSource(u32),
    StreamVolumeChanged(u32, f32),
    StreamMuteToggle(u32),
    BrightnessChanged(f32),
    KeyboardBacklightChanged(u32),
    KeyboardBacklightToggle,

    ToggleDnd,
    DismissToast(u32),
    DismissNotification(u32),
    DismissAllNotifications,
    InvokeNotification(u32, String),
    NotifAnimTick,

    RequestPower(PowerAction),
    ConfirmPower(PowerAction),
    CancelPower,

    ActionDone(Result<String, String>),
    DismissFeedback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SystemView {
    #[default]
    Dashboard,
    Wifi,
    Bluetooth,
    Audio,
    Notifications,
}

#[derive(Debug, Clone)]
pub enum SystemFeedback {
    Info(String),
    Error(String),
}
