use super::exec::{run_nmcli, run_nmcli_async};
use super::parse::{
    apply_device_details, build_saved_networks, parse_access_points, parse_batched_ssids,
    parse_saved_profile_rows, split_nmcli_escaped,
};
use crate::types::{ActiveConnection, ConnectionState, SavedNetwork, WifiSnapshot, WifiStatus};
use std::collections::HashMap;

const SAVED_FIELDS_ARGS: &[&str] = &[
    "-t",
    "-f",
    "NAME,UUID,TYPE,ACTIVE,AUTOCONNECT",
    "connection",
    "show",
];
const WIFI_LIST_FIELDS: &str = "IN-USE,SSID,BSSID,SIGNAL,SECURITY,FREQ,CHAN,RATE";

#[derive(Default)]
struct DeviceStatus {
    wifi_device: Option<String>,
    wifi_state: String,
    wifi_conn_name: String,
    ethernet_connected: bool,
}

pub async fn status_snapshot() -> WifiStatus {
    query_status_async(false, false).await.status
}

pub async fn scan_snapshot(rescan: bool) -> WifiSnapshot {
    query_status_async(true, rescan).await
}

pub(super) fn query_saved_networks_sync() -> Vec<SavedNetwork> {
    let Ok(out) = run_nmcli(SAVED_FIELDS_ARGS) else {
        return Vec::new();
    };
    let rows = parse_saved_profile_rows(&out);
    if rows.is_empty() {
        return Vec::new();
    }
    let ssid_args = build_ssid_query_args(&rows);
    let ssids = run_nmcli(&ssid_args)
        .map(|raw| parse_batched_ssids(&raw))
        .unwrap_or_default();
    build_saved_networks(rows, &ssids)
}

async fn query_saved_networks_async() -> Vec<SavedNetwork> {
    let Ok(out) = run_nmcli_async(SAVED_FIELDS_ARGS).await else {
        return Vec::new();
    };
    let rows = parse_saved_profile_rows(&out);
    if rows.is_empty() {
        return Vec::new();
    }
    let ssid_args = build_ssid_query_args(&rows);
    let ssids = run_nmcli_async(&ssid_args)
        .await
        .map(|raw| parse_batched_ssids(&raw))
        .unwrap_or_default();
    build_saved_networks(rows, &ssids)
}

fn build_ssid_query_args(rows: &[(String, String, bool, bool)]) -> Vec<&str> {
    let mut args = vec![
        "-t",
        "-f",
        "connection.uuid,802-11-wireless.ssid",
        "connection",
        "show",
    ];
    args.extend(rows.iter().map(|(_, uuid, _, _)| uuid.as_str()));
    args
}

async fn query_status_async(include_networks: bool, rescan: bool) -> WifiSnapshot {
    let mut snapshot = WifiSnapshot::default();
    let Some((enabled, dev)) = query_radio_and_devices().await else {
        return snapshot;
    };

    snapshot.status.ethernet_connected = dev.ethernet_connected;
    let Some(device) = dev.wifi_device.clone() else {
        return snapshot;
    };

    snapshot.status.available = true;
    snapshot.status.enabled = enabled;
    snapshot.status.device = Some(device.clone());

    if !enabled {
        snapshot.status.state = ConnectionState::Disabled;
        if include_networks {
            snapshot.saved = query_saved_networks_async().await;
        }
        return snapshot;
    }

    populate_enabled_snapshot(&mut snapshot, &device, &dev, include_networks, rescan).await;
    snapshot
}

async fn query_radio_and_devices() -> Option<(bool, DeviceStatus)> {
    let (radio_res, dev_res) = tokio::join!(
        run_nmcli_async(&["radio", "wifi"]),
        run_nmcli_async(&[
            "-t",
            "-f",
            "DEVICE,TYPE,STATE,CONNECTION",
            "device",
            "status"
        ]),
    );
    let (Ok(radio), Ok(dev_out)) = (radio_res, dev_res) else {
        return None;
    };
    let enabled = radio.trim().eq_ignore_ascii_case("enabled");
    Some((enabled, parse_device_status(&dev_out)))
}

async fn populate_enabled_snapshot(
    snapshot: &mut WifiSnapshot,
    device: &str,
    dev: &DeviceStatus,
    include_networks: bool,
    rescan: bool,
) {
    let is_connected = dev.wifi_state == "connected";
    let (saved, list_out, details_out) =
        fetch_wifi_details(device, include_networks, rescan, is_connected).await;

    let saved_by_ssid: HashMap<String, String> = saved
        .iter()
        .map(|s| (s.ssid.clone(), s.name.clone()))
        .collect();
    let (networks, active_ap) = parse_access_points(&list_out, &saved_by_ssid);

    apply_connection_state(&mut snapshot.status, dev, active_ap, details_out);
    if include_networks {
        snapshot.networks = networks;
        snapshot.saved = saved;
    }
}

async fn fetch_wifi_details(
    device: &str,
    include_networks: bool,
    rescan: bool,
    is_connected: bool,
) -> (Vec<SavedNetwork>, String, Option<String>) {
    tokio::join!(
        fetch_saved_if(include_networks),
        fetch_wifi_list(device, rescan),
        fetch_device_show(device, include_networks && is_connected),
    )
}

async fn fetch_saved_if(include_networks: bool) -> Vec<SavedNetwork> {
    if include_networks {
        query_saved_networks_async().await
    } else {
        Vec::new()
    }
}

async fn fetch_wifi_list(device: &str, rescan: bool) -> String {
    let rescan_flag = if rescan { "yes" } else { "no" };
    let args = [
        "-t",
        "-f",
        WIFI_LIST_FIELDS,
        "device",
        "wifi",
        "list",
        "ifname",
        device,
        "--rescan",
        rescan_flag,
    ];
    run_nmcli_async(&args).await.unwrap_or_default()
}

async fn fetch_device_show(device: &str, enabled: bool) -> Option<String> {
    if enabled {
        run_nmcli_async(&["-t", "device", "show", device])
            .await
            .ok()
    } else {
        None
    }
}

fn parse_device_status(dev_out: &str) -> DeviceStatus {
    let mut status = DeviceStatus::default();
    for line in dev_out.lines().filter(|l| !l.trim().is_empty()) {
        let fields = split_nmcli_escaped(line);
        if fields.len() < 4 {
            continue;
        }
        match fields[1].as_str() {
            "wifi" if status.wifi_device.is_none() => {
                status.wifi_device = Some(fields[0].clone());
                status.wifi_state = fields[2].clone();
                status.wifi_conn_name = fields[3].clone();
            }
            "ethernet" if fields[2] == "connected" => status.ethernet_connected = true,
            _ => {}
        }
    }
    status
}

fn apply_connection_state(
    status: &mut WifiStatus,
    dev: &DeviceStatus,
    active_ap: Option<ActiveConnection>,
    details_out: Option<String>,
) {
    if dev.wifi_state == "connected" {
        status.state = ConnectionState::Connected;
        let mut active = active_ap.unwrap_or_else(|| ActiveConnection {
            ssid: dev.wifi_conn_name.clone(),
            connection_name: dev.wifi_conn_name.clone(),
            ..Default::default()
        });
        if let Some(details) = details_out {
            apply_device_details(&details, &mut active);
        }
        status.active = Some(active);
    } else if dev.wifi_state.starts_with("connecting") {
        let target = if dev.wifi_conn_name.is_empty() || dev.wifi_conn_name == "--" {
            "network".to_string()
        } else {
            dev.wifi_conn_name.clone()
        };
        status.state = ConnectionState::Connecting(target);
    } else {
        status.state = ConnectionState::Disconnected;
    }
}
