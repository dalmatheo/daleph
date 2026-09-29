use super::SecurityKind;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ConnectionState {
    #[default]
    Unavailable,
    Disabled,
    Disconnected,
    Connecting(String),
    Connected,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WifiStatus {
    pub available: bool,
    pub enabled: bool,
    pub device: Option<String>,
    pub state: ConnectionState,
    pub active: Option<ActiveConnection>,
    pub ethernet_connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActiveConnection {
    pub ssid: String,
    pub connection_name: String,
    pub bssid: String,
    pub signal: u8,
    pub security: SecurityKind,
    pub security_raw: String,
    pub frequency_mhz: Option<u32>,
    pub channel: Option<u16>,
    pub rate_mbps: Option<u32>,
    pub ipv4: Option<String>,
    pub gateway: Option<String>,
    pub dns: Vec<String>,
    pub mac: Option<String>,
}

impl ActiveConnection {
    pub fn band_label(&self) -> Option<&'static str> {
        band_from_mhz(self.frequency_mhz?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessPoint {
    pub ssid: String,
    pub bssid: String,
    pub signal: u8,
    pub security: SecurityKind,
    pub security_raw: String,
    pub frequency_mhz: Option<u32>,
    pub channel: Option<u16>,
    pub in_use: bool,
    pub saved: bool,
    pub saved_profile: Option<String>,
}

impl AccessPoint {
    pub fn band_label(&self) -> Option<&'static str> {
        band_from_mhz(self.frequency_mhz?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedNetwork {
    pub name: String,
    pub uuid: String,
    pub ssid: String,
    pub autoconnect: bool,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WifiSnapshot {
    pub status: WifiStatus,
    pub networks: Vec<AccessPoint>,
    pub saved: Vec<SavedNetwork>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WifiEvent {
    Status(WifiStatus),
}

fn band_from_mhz(freq: u32) -> Option<&'static str> {
    match freq {
        2400..=2500 => Some("2.4 GHz"),
        5000..=5900 => Some("5 GHz"),
        5925..=7125 => Some("6 GHz"),
        _ => None,
    }
}
