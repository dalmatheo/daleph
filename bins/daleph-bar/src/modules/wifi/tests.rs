use super::*;
use daleph_wifi::{AccessPoint, SecurityKind};

#[test]
fn escape_steps_back_from_subview_before_closing() {
    let mut state = WifiState::default();
    assert!(state.handle_escape()); // on root -> close

    state.view = WifiView::Connect(Box::new(ConnectForm::for_hidden()));
    assert!(!state.handle_escape()); // steps back to Networks
    assert!(matches!(state.view, WifiView::Networks));
    assert!(state.handle_escape()); // now closes
}

#[test]
fn connect_form_only_includes_bssid_when_pinned() {
    let ap = AccessPoint {
        ssid: "Home".into(),
        bssid: "AA:BB:CC:DD:EE:FF".into(),
        signal: 80,
        security: SecurityKind::WpaPsk,
        security_raw: "WPA2".into(),
        frequency_mhz: Some(5180),
        channel: Some(36),
        in_use: false,
        saved: false,
        saved_profile: None,
    };
    let mut form = ConnectForm::for_ap(&ap);
    assert!(form.to_request().bssid.is_none());

    form.pin_bssid = true;
    form.req.bssid = form.scanned_bssid.clone();
    assert_eq!(
        form.to_request().bssid.as_deref(),
        Some("AA:BB:CC:DD:EE:FF")
    );
}
