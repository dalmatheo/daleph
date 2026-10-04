use super::exec::{run_blocking, run_nmcli, WifiError};
use super::parse::split_nmcli_escaped;
use super::scan::query_saved_networks_sync;
use crate::types::{ConnectRequest, EapMethod, IpMethod, SecurityKind};

pub async fn connect(req: ConnectRequest) -> Result<(), WifiError> {
    run_blocking(move || connect_sync(req)).await
}

pub(super) fn validate_connect_request(req: &ConnectRequest) -> Result<(), WifiError> {
    if req.ssid.trim().is_empty() {
        return Err(WifiError::InvalidInput(
            "Network name (SSID) is required.".into(),
        ));
    }

    validate_security(req)?;

    if req.ip_method == IpMethod::Manual {
        let ip = req.static_ip.trim();
        if !ip.contains('/') || ip.len() < 9 {
            return Err(WifiError::InvalidInput(
                "Manual IPv4 must include prefix, e.g. 192.168.1.50/24.".into(),
            ));
        }
    }

    Ok(())
}

fn validate_security(req: &ConnectRequest) -> Result<(), WifiError> {
    match req.security {
        SecurityKind::Open => Ok(()),
        SecurityKind::WpaPsk | SecurityKind::Wpa3Sae if req.password.len() < 8 => Err(
            WifiError::InvalidInput("WPA2/WPA3 password must be at least 8 characters.".into()),
        ),
        SecurityKind::Wep if req.password.is_empty() => {
            Err(WifiError::InvalidInput("WEP key is required.".into()))
        }
        SecurityKind::Enterprise if req.identity.trim().is_empty() => Err(WifiError::InvalidInput(
            "Identity (username) is required for 802.1X Enterprise.".into(),
        )),
        SecurityKind::Enterprise if req.eap_method != EapMethod::Tls && req.password.is_empty() => {
            Err(WifiError::InvalidInput(
                "Password is required for this EAP method.".into(),
            ))
        }
        _ => Ok(()),
    }
}

pub(super) fn build_add_args(device: &str, con_name: &str, req: &ConnectRequest) -> Vec<String> {
    let mut args = vec![
        "connection".into(),
        "add".into(),
        "type".into(),
        "wifi".into(),
        "ifname".into(),
        device.into(),
        "con-name".into(),
        con_name.into(),
        "ssid".into(),
        req.ssid.trim().into(),
        "connection.autoconnect".into(),
        if req.autoconnect { "yes" } else { "no" }.into(),
    ];

    append_wireless_args(&mut args, req);
    append_security_args(&mut args, req);
    append_ipv4_args(&mut args, req);
    args
}

fn append_wireless_args(args: &mut Vec<String>, req: &ConnectRequest) {
    if req.hidden {
        push_pair(args, "802-11-wireless.hidden", "yes");
    }
    if let Some(bssid) = req
        .bssid
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        push_pair(args, "802-11-wireless.bssid", bssid);
    }
    if let Some(band) = req.band.nm_value() {
        push_pair(args, "802-11-wireless.band", band);
    }
    push_pair(
        args,
        "802-11-wireless.cloned-mac-address",
        req.mac_mode.nm_value(),
    );
    if req.metered {
        push_pair(args, "connection.metered", "yes");
    }
}

fn append_security_args(args: &mut Vec<String>, req: &ConnectRequest) {
    match req.security {
        SecurityKind::Open => {}
        SecurityKind::WpaPsk => {
            push_pair(args, "wifi-sec.key-mgmt", "wpa-psk");
            push_pair(args, "wifi-sec.psk", &req.password);
        }
        SecurityKind::Wpa3Sae => {
            push_pair(args, "wifi-sec.key-mgmt", "sae");
            push_pair(args, "wifi-sec.psk", &req.password);
        }
        SecurityKind::Wep => {
            push_pair(args, "wifi-sec.key-mgmt", "none");
            push_pair(args, "wifi-sec.wep-key-type", "key");
            push_pair(args, "wifi-sec.wep-key0", &req.password);
        }
        SecurityKind::Enterprise => append_enterprise_args(args, req),
    }
}

fn append_enterprise_args(args: &mut Vec<String>, req: &ConnectRequest) {
    push_pair(args, "wifi-sec.key-mgmt", "wpa-eap");
    push_pair(args, "802-1x.eap", req.eap_method.nm_value());
    push_pair(args, "802-1x.identity", req.identity.trim());
    if !req.password.is_empty() {
        push_pair(args, "802-1x.password", &req.password);
    }
    if req.eap_method.uses_phase2() {
        push_pair(args, "802-1x.phase2-auth", req.phase2_auth.nm_value());
    }
    if !req.anonymous_identity.trim().is_empty() {
        push_pair(
            args,
            "802-1x.anonymous-identity",
            req.anonymous_identity.trim(),
        );
    }
    if !req.ca_cert.trim().is_empty() {
        push_pair(args, "802-1x.ca-cert", req.ca_cert.trim());
    }
}

fn append_ipv4_args(args: &mut Vec<String>, req: &ConnectRequest) {
    let dns_clean: Vec<&str> = req
        .dns
        .split([',', ' ', ';'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    match req.ip_method {
        IpMethod::Dhcp => {
            push_pair(args, "ipv4.method", "auto");
            if !dns_clean.is_empty() {
                push_pair(args, "ipv4.dns", &dns_clean.join(","));
                push_pair(args, "ipv4.ignore-auto-dns", "yes");
            }
        }
        IpMethod::Manual => {
            push_pair(args, "ipv4.method", "manual");
            push_pair(args, "ipv4.addresses", req.static_ip.trim());
            if !req.gateway.trim().is_empty() {
                push_pair(args, "ipv4.gateway", req.gateway.trim());
            }
            if !dns_clean.is_empty() {
                push_pair(args, "ipv4.dns", &dns_clean.join(","));
            }
        }
    }
}

fn push_pair(args: &mut Vec<String>, key: &str, value: &str) {
    args.push(key.into());
    args.push(value.into());
}

fn find_wifi_device_sync() -> Result<String, WifiError> {
    let out = run_nmcli(&["-t", "-f", "DEVICE,TYPE", "device", "status"])?;
    for line in out.lines() {
        let fields = split_nmcli_escaped(line);
        if fields.len() >= 2 && fields[1] == "wifi" {
            return Ok(fields[0].clone());
        }
    }
    Err(WifiError::CommandFailed("No Wi-Fi adapter found.".into()))
}

fn connect_sync(req: ConnectRequest) -> Result<(), WifiError> {
    validate_connect_request(&req)?;
    let device = find_wifi_device_sync()?;
    let ssid = req.ssid.trim().to_string();

    let existing_saved = query_saved_networks_sync();
    for profile in existing_saved
        .iter()
        .filter(|p| p.ssid == ssid || p.name == ssid)
    {
        let _ = run_nmcli(&["connection", "delete", "uuid", &profile.uuid]);
    }

    let args = build_add_args(&device, &ssid, &req);
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_nmcli(&arg_refs)?;

    if let Err(err) = run_nmcli(&["connection", "up", "id", &ssid, "ifname", &device]) {
        let _ = run_nmcli(&["connection", "delete", "id", &ssid]);
        return Err(err);
    }

    Ok(())
}
