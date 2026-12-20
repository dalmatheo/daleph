use crate::modules::system::SystemMessage;
use crate::modules::wifi::WifiMessage;
use iced_layershell::to_layer_message;
use std::collections::HashSet;
use std::time::Instant;

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    Hyprland(daleph_hyprland::Event),
    WorkspacesOccupied(HashSet<u32>),
    RefreshMonitors,
    MonitorsSynced(
        Vec<daleph_hyprland::MonitorSnapshot>,
        HashSet<u32>,
        Option<daleph_hyprland::HyprsplitState>,
    ),
    HyprsplitSynced(Option<daleph_hyprland::HyprsplitState>),
    HyprsplitMonitorSynced {
        count: u32,
        monitor: daleph_hyprland::HyprsplitMonitor,
    },
    MonitorBarSynced {
        monitor_name: String,
        monitor_id: u32,
        active_workspace: u32,
        occupied: HashSet<u32>,
    },
    ReloadRequested,
    WorkspaceClicked {
        monitor: Option<String>,
        local: u32,
        raw_id: u32,
        use_hyprsplit: bool,
    },
    ToggleCalendar(usize),
    CalendarPrevious,
    CalendarNext,
    CalendarToday,
    Tray(daleph_tray::TrayEvent),
    TrayActivate(String),
    TraySecondary(String),
    TrayContextMenu(usize, String),
    TrayOpenMenu(usize, String),
    TrayMenuClick(i32),
    TrayMenuBack,
    Wifi(WifiMessage),
    System(SystemMessage),
    EscapePressed,
    ClosePopup,
    WindowUnfocused(iced::window::Id),
    BarHover(usize, crate::animation::HoverId, bool),
    PopupHover(crate::animation::HoverId, bool),
    Frame(Instant),
    PopupReady(iced::window::Id),
    ToastReady(iced::window::Id),
    TrimMemory,
    Noop,
}
