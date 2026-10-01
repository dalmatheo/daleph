use crate::types::{AccessPoint, ActiveConnection, SavedNetwork, SecurityKind};
use std::collections::HashMap;

pub(super) fn split_nmcli_escaped(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars();

    while let Some(ch) = chars.next() {
        if ch == '\\' {
            current.push(chars.next().unwrap_or('\\'));
        } else if ch == ':' {
            fields.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    fields.push(current);
    fields
}

pub(super) fn parse_security(raw: &str) -> SecurityKind {
    let upper = raw.trim().to_ascii_uppercase();
    if upper.is_empty() || upper == "--" || upper == "NONE" || upper == "OPEN" {
        SecurityKind::Open
    } else if upper.contains("802.1X") || upper.contains("EAP") {
        SecurityKind::Enterprise
    } else if upper.contains("WPA3") || upper.contains("SAE") {
        if upper.contains("WPA2") || upper.contains("WPA1") {
            SecurityKind::WpaPsk
        } else {
            SecurityKind::Wpa3Sae
        }
    } else if upper.contains("WEP") {
        SecurityKind::Wep
    } else {
        SecurityKind::WpaPsk
    }
}

pub(super) fn parse_batched_ssids(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut current_uuid: Option<String> = None;

    for line in raw.lines() {
        let Some((key, val)) = line.split_once(':') else {
            continue;
        };
        let val = val.trim();
        if key == "connection.uuid" {
            current_uuid = (!val.is_empty()).then(|| val.to_string());
        } else if key == "802-11-wireless.ssid" && !val.is_empty() {
            if let Some(uuid) = current_uuid.as_ref() {
                map.insert(uuid.clone(), val.to_string());
            }
        }
    }

    map
}

pub(super) fn parse_saved_profile_rows(out: &str) -> Vec<(String, String, bool, bool)> {
    out.lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let fields = split_nmcli_escaped(line);
            if fields.len() < 5 || fields[2] != "802-11-wireless" {
                return None;
            }
            Some((
                fields[0].clone(),
                fields[1].clone(),
                fields[3] == "yes",
                fields[4] == "yes",
            ))
        })
        .collect()
}

pub(super) fn build_saved_networks(
    rows: Vec<(String, String, bool, bool)>,
    ssids: &HashMap<String, String>,
) -> Vec<SavedNetwork> {
    let mut saved: Vec<SavedNetwork> = rows
        .into_iter()
        .map(|(name, uuid, active, autoconnect)| {
            let ssid = ssids.get(&uuid).cloned().unwrap_or_else(|| name.clone());
            SavedNetwork {
                name,
                uuid,
                ssid,
                autoconnect,
                active,
            }
        })
        .collect();

    saved.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    saved
}

pub(super) fn parse_access_points(
    raw: &str,
    saved_by_ssid: &HashMap<String, String>,
) -> (Vec<AccessPoint>, Option<ActiveConnection>) {
    let mut by_ssid: HashMap<String, AccessPoint> = HashMap::new();
    let mut active_ap: Option<ActiveConnection> = None;

    for line in raw.lines().filter(|l| !l.trim().is_empty()) {
        let Some((candidate, active)) = parse_ap_line(line, saved_by_ssid) else {
            continue;
        };
        if active.is_some() {
            active_ap = active;
        }
        insert_preferred_ap(&mut by_ssid, candidate);
    }

    let mut aps: Vec<AccessPoint> = by_ssid.into_values().collect();
    aps.sort_by(|a, b| {
        b.in_use
            .cmp(&a.in_use)
            .then_with(|| b.saved.cmp(&a.saved))
            .then_with(|| b.signal.cmp(&a.signal))
            .then_with(|| a.ssid.to_lowercase().cmp(&b.ssid.to_lowercase()))
    });
    (aps, active_ap)
}

pub(super) fn apply_device_details(out: &str, active: &mut ActiveConnection) {
    for line in out.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let val = value.trim();
        if val.is_empty() || val == "--" {
            continue;
        }
        if key == "GENERAL.CONNECTION" {
            active.connection_name = val.to_string();
        } else if key == "GENERAL.HWADDR" {
            active.mac = Some(val.to_string());
        } else if key.starts_with("IP4.ADDRESS") && active.ipv4.is_none() {
            active.ipv4 = Some(val.to_string());
        } else if key == "IP4.GATEWAY" {
            active.gateway = Some(val.to_string());
        } else if key.starts_with("IP4.DNS") {
            active.dns.push(val.to_string());
        }
    }
}

fn parse_ap_line(
    line: &str,
    saved_by_ssid: &HashMap<String, String>,
) -> Option<(AccessPoint, Option<ActiveConnection>)> {
    let fields = split_nmcli_escaped(line);
    let ssid = fields.get(1)?.trim().to_string();
    if fields.len() < 8 || ssid.is_empty() {
        return None;
    }
    let in_use = fields[0].trim() == "*";
    let saved_profile = saved_by_ssid.get(&ssid).cloned();
    let ap = AccessPoint {
        ssid,
        bssid: fields[2].trim().to_string(),
        signal: fields[3].trim().parse::<u8>().unwrap_or(0).min(100),
        security: parse_security(&fields[4]),
        security_raw: format_security_raw(&fields[4]),
        frequency_mhz: parse_first_u32(&fields[5]),
        channel: fields[6].trim().parse::<u16>().ok(),
        in_use,
        saved: saved_profile.is_some(),
        saved_profile,
    };
    let active = in_use.then(|| active_from_ap(&ap, parse_first_u32(&fields[7])));
    Some((ap, active))
}

fn active_from_ap(ap: &AccessPoint, rate_mbps: Option<u32>) -> ActiveConnection {
    ActiveConnection {
        ssid: ap.ssid.clone(),
        connection_name: ap.saved_profile.clone().unwrap_or_else(|| ap.ssid.clone()),
        bssid: ap.bssid.clone(),
        signal: ap.signal,
        security: ap.security,
        security_raw: ap.security_raw.clone(),
        frequency_mhz: ap.frequency_mhz,
        channel: ap.channel,
        rate_mbps,
        ..Default::default()
    }
}

fn insert_preferred_ap(by_ssid: &mut HashMap<String, AccessPoint>, candidate: AccessPoint) {
    match by_ssid.get(&candidate.ssid) {
        Some(existing) if existing.in_use && !candidate.in_use => {}
        Some(existing) if !candidate.in_use && existing.signal >= candidate.signal => {}
        _ => {
            by_ssid.insert(candidate.ssid.clone(), candidate);
        }
    }
}

fn parse_first_u32(raw: &str) -> Option<u32> {
    raw.split_whitespace().next()?.parse::<u32>().ok()
}

fn format_security_raw(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "--" {
        "Open".to_string()
    } else {
        trimmed.to_string()
    }
}
