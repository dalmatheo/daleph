use daleph_wifi::{
    AccessPoint, EapMethod, IpMethod, MacMode, Phase2Auth, SecurityKind, WifiBand, WifiEvent,
    WifiSnapshot,
};

#[derive(Debug, Clone)]
pub enum WifiMessage {
    ClosePopup,
    Event(WifiEvent),
    Snapshot(WifiSnapshot),
    ToggleRadio,
    Rescan,
    ShowNetworks,
    ShowDetails,
    ShowSaved,
    OpenConnectForm(AccessPoint),
    OpenHiddenForm,
    ConnectSaved(String),
    Disconnect,
    Forget(String),
    ToggleAutoconnect(String, bool),

    FormSsid(String),
    FormSecurity(SecurityKind),
    FormPassword(String),
    FormToggleShowPassword,
    FormEapMethod(EapMethod),
    FormPhase2Auth(Phase2Auth),
    FormIdentity(String),
    FormAnonymousIdentity(String),
    FormCaCert(String),
    FormToggleAdvanced,
    FormToggleHidden,
    FormToggleAutoconnect,
    FormBand(WifiBand),
    FormMacMode(MacMode),
    FormTogglePinBssid,
    FormBssid(String),
    FormToggleMetered,
    FormIpMethod(IpMethod),
    FormStaticIp(String),
    FormGateway(String),
    FormDns(String),
    SubmitConnect,

    ActionDone(Result<String, String>),
    DismissFeedback,
}

#[derive(Debug, Clone)]
pub enum WifiFeedback {
    Info(String),
    Error(String),
}
