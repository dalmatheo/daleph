use crate::{query_hyprland_socket_sync, request};
use serde::Deserialize;

#[derive(Deserialize)]
struct ActiveWorkspaceRef {
    id: i32,
}

#[derive(Deserialize)]
struct MonitorInfo {
    name: String,
    id: u32,
    #[serde(rename = "refreshRate", default)]
    refresh_rate: f32,
    #[serde(default)]
    focused: bool,
    #[serde(rename = "activeWorkspace")]
    active_workspace: ActiveWorkspaceRef,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorSnapshot {
    pub name: String,
    pub id: u32,
    pub active_workspace: u32,
    pub refresh_rate: f32,
}

fn clamp_hz(raw: f32) -> Option<f32> {
    (raw.is_finite() && raw >= 24.0).then(|| raw.clamp(30.0, 360.0))
}

pub fn parse_monitors_json(json: &str) -> Vec<MonitorSnapshot> {
    let Ok(monitors) = serde_json::from_str::<Vec<MonitorInfo>>(json) else {
        return Vec::new();
    };
    monitors
        .into_iter()
        .map(|m| MonitorSnapshot {
            name: m.name,
            id: m.id,
            active_workspace: u32::try_from(m.active_workspace.id).unwrap_or(1),
            refresh_rate: clamp_hz(m.refresh_rate).unwrap_or(60.0),
        })
        .collect()
}

pub fn get_monitor_snapshots_sync() -> Vec<MonitorSnapshot> {
    query_hyprland_socket_sync("j/monitors")
        .map(|json| parse_monitors_json(&json))
        .unwrap_or_default()
}

pub async fn get_monitors() -> Vec<MonitorSnapshot> {
    request("j/monitors")
        .await
        .map(|json| parse_monitors_json(&json))
        .unwrap_or_default()
}

pub fn get_active_workspace_for_monitor(monitor_name: &str) -> Option<u32> {
    let json_str = query_hyprland_socket_sync("j/monitors")?;
    let monitors: Vec<MonitorInfo> = serde_json::from_str(&json_str).ok()?;
    monitors
        .into_iter()
        .find(|m| m.name == monitor_name)
        .and_then(|m| u32::try_from(m.active_workspace.id).ok())
}

pub fn parse_monitor_refresh_rate(json: &str, monitor_name: &str) -> Option<f32> {
    let monitors: Vec<MonitorInfo> = serde_json::from_str(json).ok()?;
    monitors
        .into_iter()
        .find(|m| m.name == monitor_name)
        .and_then(|m| clamp_hz(m.refresh_rate))
}

pub fn get_monitor_refresh_rate(monitor_name: &str) -> f32 {
    query_hyprland_socket_sync("j/monitors")
        .and_then(|json| parse_monitor_refresh_rate(&json, monitor_name))
        .unwrap_or(60.0)
}

pub fn get_focused_monitor_refresh_rate() -> f32 {
    let Some(json) = query_hyprland_socket_sync("j/monitors") else {
        return 60.0;
    };
    let Ok(monitors) = serde_json::from_str::<Vec<MonitorInfo>>(&json) else {
        return 60.0;
    };
    monitors
        .iter()
        .find(|m| m.focused)
        .or_else(|| monitors.first())
        .and_then(|m| clamp_hz(m.refresh_rate))
        .unwrap_or(60.0)
}

pub fn get_monitors_sync() -> Vec<(String, u32, u32)> {
    get_monitor_snapshots_sync()
        .into_iter()
        .map(|m| (m.name, m.id, m.active_workspace))
        .collect()
}

pub async fn get_connected_monitors() -> Vec<String> {
    get_monitor_snapshots_sync()
        .into_iter()
        .map(|m| m.name)
        .collect()
}
