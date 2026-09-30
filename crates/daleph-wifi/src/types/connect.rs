use super::{AccessPoint, EapMethod, Phase2Auth, SecurityKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IpMethod {
    #[default]
    Dhcp,
    Manual,
}

impl IpMethod {
    pub const ALL: [IpMethod; 2] = [IpMethod::Dhcp, IpMethod::Manual];

    pub fn label(self) -> &'static str {
        match self {
            IpMethod::Dhcp => "DHCP (Auto)",
            IpMethod::Manual => "Manual (Static)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WifiBand {
    #[default]
    Auto,
    Band24Ghz,
    Band5Ghz,
}

impl WifiBand {
    pub const ALL: [WifiBand; 3] = [WifiBand::Auto, WifiBand::Band24Ghz, WifiBand::Band5Ghz];

    pub fn label(self) -> &'static str {
        match self {
            WifiBand::Auto => "Auto",
            WifiBand::Band24Ghz => "2.4 GHz",
            WifiBand::Band5Ghz => "5 GHz",
        }
    }

    pub fn nm_value(self) -> Option<&'static str> {
        match self {
            WifiBand::Auto => None,
            WifiBand::Band24Ghz => Some("bg"),
            WifiBand::Band5Ghz => Some("a"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MacMode {
    #[default]
    Preserve,
    Random,
    Stable,
}

impl MacMode {
    pub const ALL: [MacMode; 3] = [MacMode::Preserve, MacMode::Random, MacMode::Stable];

    pub fn label(self) -> &'static str {
        match self {
            MacMode::Preserve => "Preserve",
            MacMode::Random => "Random",
            MacMode::Stable => "Stable",
        }
    }

    pub fn nm_value(self) -> &'static str {
        match self {
            MacMode::Preserve => "preserve",
            MacMode::Random => "random",
            MacMode::Stable => "stable",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectRequest {
    pub ssid: String,
    pub bssid: Option<String>,
    pub hidden: bool,
    pub security: SecurityKind,
    pub password: String,
    pub eap_method: EapMethod,
    pub phase2_auth: Phase2Auth,
    pub identity: String,
    pub anonymous_identity: String,
    pub ca_cert: String,
    pub autoconnect: bool,
    pub band: WifiBand,
    pub mac_mode: MacMode,
    pub ip_method: IpMethod,
    pub static_ip: String,
    pub gateway: String,
    pub dns: String,
    pub metered: bool,
}

impl ConnectRequest {
    pub fn for_access_point(ap: &AccessPoint) -> Self {
        Self::with_defaults(ap.ssid.clone(), false, ap.security)
    }

    pub fn for_hidden() -> Self {
        Self::with_defaults(String::new(), true, SecurityKind::WpaPsk)
    }

    fn with_defaults(ssid: String, hidden: bool, security: SecurityKind) -> Self {
        Self {
            ssid,
            bssid: None,
            hidden,
            security,
            password: String::new(),
            eap_method: EapMethod::Peap,
            phase2_auth: Phase2Auth::Mschapv2,
            identity: String::new(),
            anonymous_identity: String::new(),
            ca_cert: String::new(),
            autoconnect: true,
            band: WifiBand::Auto,
            mac_mode: MacMode::Preserve,
            ip_method: IpMethod::Dhcp,
            static_ip: String::new(),
            gateway: String::new(),
            dns: String::new(),
            metered: false,
        }
    }
}
