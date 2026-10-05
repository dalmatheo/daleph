use super::connect::{build_add_args, validate_connect_request};
use super::parse::{parse_access_points, parse_batched_ssids, parse_security, split_nmcli_escaped};
use crate::types::{
    ConnectRequest, EapMethod, IpMethod, MacMode, Phase2Auth, SecurityKind, WifiBand,
};
use std::collections::HashMap;

#[test]
fn unescapes_nmcli_colons_and_backslashes() {
    let line = r"*:My\:Home\\WiFi:AA\:BB\:CC\:DD\:EE\:FF:82:WPA2 WPA3:5180 MHz:36:866 Mbit/s";
    let fields = split_nmcli_escaped(line);
    assert_eq!(fields[0], "*");
    assert_eq!(fields[1], r"My:Home\WiFi");
    assert_eq!(fields[2], "AA:BB:CC:DD:EE:FF");
    assert_eq!(fields[3], "82");
    assert_eq!(fields[4], "WPA2 WPA3");
    assert_eq!(fields[5], "5180 MHz");
    assert_eq!(fields[6], "36");
    assert_eq!(fields[7], "866 Mbit/s");
}

#[test]
fn parses_security_variants() {
    assert_eq!(parse_security("--"), SecurityKind::Open);
    assert_eq!(parse_security(""), SecurityKind::Open);
    assert_eq!(parse_security("WPA2"), SecurityKind::WpaPsk);
    assert_eq!(parse_security("WPA3"), SecurityKind::Wpa3Sae);
    assert_eq!(parse_security("WPA2 802.1X"), SecurityKind::Enterprise);
    assert_eq!(parse_security("WEP"), SecurityKind::Wep);
}

#[test]
fn deduplicates_and_sorts_access_points() {
    let raw = "\
 :Office:11\\:22\\:33\\:44\\:55\\:01:40:WPA2:2437 MHz:6:130 Mbit/s
 :Office:11\\:22\\:33\\:44\\:55\\:02:88:WPA2:5180 MHz:36:866 Mbit/s
*:Home:AA\\:BB\\:CC\\:DD\\:EE\\:FF:60:WPA3:5220 MHz:44:866 Mbit/s
 :Cafe:CC\\:DD\\:EE\\:FF\\:00\\:11:95:--:2412 MHz:1:54 Mbit/s
 : :00\\:00\\:00\\:00\\:00\\:00:50:WPA2:2412 MHz:1:54 Mbit/s
";
    let saved = HashMap::from([("Office".into(), "Office".into())]);
    let (aps, active) = parse_access_points(raw, &saved);

    assert_eq!(active.unwrap().ssid, "Home");
    let ssids: Vec<&str> = aps.iter().map(|ap| ap.ssid.as_str()).collect();
    assert_eq!(ssids, vec!["Home", "Office", "Cafe"]);
    assert_eq!(aps[1].signal, 88);
    assert_eq!(aps[1].band_label(), Some("5 GHz"));
}

fn sample_enterprise_request() -> ConnectRequest {
    let mut req = ConnectRequest::for_hidden();
    req.ssid = "Eduroam".into();
    req.security = SecurityKind::Enterprise;
    req.eap_method = EapMethod::Ttls;
    req.phase2_auth = Phase2Auth::Pap;
    req.identity = "alice@uni.edu".into();
    req.anonymous_identity = "anon@uni.edu".into();
    req.password = "secret123".into();
    req.band = WifiBand::Band5Ghz;
    req.mac_mode = MacMode::Random;
    req.ip_method = IpMethod::Manual;
    req.static_ip = "10.0.0.42/24".into();
    req.gateway = "10.0.0.1".into();
    req.dns = "1.1.1.1, 9.9.9.9".into();
    req.metered = true;
    req
}

#[test]
fn builds_enterprise_and_manual_ip_args() {
    let req = sample_enterprise_request();
    assert!(validate_connect_request(&req).is_ok());

    let args = build_add_args("wlan0", "Eduroam", &req);
    let expected = [
        ["wifi-sec.key-mgmt", "wpa-eap"],
        ["802-1x.eap", "ttls"],
        ["802-1x.phase2-auth", "pap"],
        ["802-1x.identity", "alice@uni.edu"],
        ["802-11-wireless.hidden", "yes"],
        ["802-11-wireless.band", "a"],
        ["802-11-wireless.cloned-mac-address", "random"],
        ["ipv4.method", "manual"],
        ["ipv4.addresses", "10.0.0.42/24"],
        ["ipv4.dns", "1.1.1.1,9.9.9.9"],
        ["connection.metered", "yes"],
    ];
    for pair in expected {
        assert!(
            args.windows(2).any(|w| w == pair),
            "missing arg pair {pair:?}"
        );
    }
}

#[test]
fn rejects_invalid_connect_requests() {
    let mut req = ConnectRequest::for_hidden();
    assert!(validate_connect_request(&req).is_err()); // empty SSID
    req.ssid = "TestNet".into();
    req.password = "short".into();
    assert!(validate_connect_request(&req).is_err()); // < 8 chars for WPA2
    req.password = "longenough".into();
    assert!(validate_connect_request(&req).is_ok());
}

#[test]
fn parses_batched_ssids_in_single_pass() {
    let raw = "\
connection.uuid:1111-2222
802-11-wireless.ssid:Home_5G
connection.uuid:3333-4444
802-11-wireless.ssid:Office:Guest
";
    let map = parse_batched_ssids(raw);
    assert_eq!(map.get("1111-2222").map(String::as_str), Some("Home_5G"));
    assert_eq!(
        map.get("3333-4444").map(String::as_str),
        Some("Office:Guest")
    );
}
