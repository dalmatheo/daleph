use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SecurityKind {
    #[default]
    Open,
    WpaPsk,
    Wpa3Sae,
    Wep,
    Enterprise,
}

impl SecurityKind {
    pub const ALL: [SecurityKind; 5] = [
        SecurityKind::Open,
        SecurityKind::WpaPsk,
        SecurityKind::Wpa3Sae,
        SecurityKind::Wep,
        SecurityKind::Enterprise,
    ];

    pub fn short_label(self) -> &'static str {
        match self {
            SecurityKind::Open => "Open",
            SecurityKind::WpaPsk => "WPA2",
            SecurityKind::Wpa3Sae => "WPA3",
            SecurityKind::Wep => "WEP",
            SecurityKind::Enterprise => "802.1X",
        }
    }

    pub fn needs_password(self) -> bool {
        !matches!(self, SecurityKind::Open)
    }
}

impl fmt::Display for SecurityKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SecurityKind::Open => "Open (None)",
            SecurityKind::WpaPsk => "WPA / WPA2 Personal",
            SecurityKind::Wpa3Sae => "WPA3 Personal (SAE)",
            SecurityKind::Wep => "WEP (Legacy)",
            SecurityKind::Enterprise => "WPA2/3 Enterprise (802.1X)",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EapMethod {
    #[default]
    Peap,
    Ttls,
    Pwd,
    Tls,
}

impl EapMethod {
    pub const ALL: [EapMethod; 4] = [
        EapMethod::Peap,
        EapMethod::Ttls,
        EapMethod::Pwd,
        EapMethod::Tls,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EapMethod::Peap => "PEAP",
            EapMethod::Ttls => "TTLS",
            EapMethod::Pwd => "PWD",
            EapMethod::Tls => "TLS",
        }
    }

    pub fn nm_value(self) -> &'static str {
        match self {
            EapMethod::Peap => "peap",
            EapMethod::Ttls => "ttls",
            EapMethod::Pwd => "pwd",
            EapMethod::Tls => "tls",
        }
    }

    pub fn uses_phase2(self) -> bool {
        matches!(self, EapMethod::Peap | EapMethod::Ttls)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase2Auth {
    #[default]
    Mschapv2,
    Pap,
    Gtc,
}

impl Phase2Auth {
    pub const ALL: [Phase2Auth; 3] = [Phase2Auth::Mschapv2, Phase2Auth::Pap, Phase2Auth::Gtc];

    pub fn label(self) -> &'static str {
        match self {
            Phase2Auth::Mschapv2 => "MSCHAPv2",
            Phase2Auth::Pap => "PAP",
            Phase2Auth::Gtc => "GTC",
        }
    }

    pub fn nm_value(self) -> &'static str {
        match self {
            Phase2Auth::Mschapv2 => "mschapv2",
            Phase2Auth::Pap => "pap",
            Phase2Auth::Gtc => "gtc",
        }
    }
}
