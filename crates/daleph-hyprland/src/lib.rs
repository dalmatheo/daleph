mod event;
mod hyprsplit;
mod monitors;
mod socket;

pub use event::Event;
pub use hyprsplit::{
    dispatch_split_workspace, dispatch_workspace_for_monitor, get_hyprsplit_state,
    get_hyprsplit_state_sync, parse_hyprsplit_state, HyprsplitMonitor, HyprsplitState,
    HyprsplitWorkspace,
};
pub use monitors::{
    get_active_workspace_for_monitor, get_connected_monitors, get_focused_monitor_refresh_rate,
    get_monitor_refresh_rate, get_monitor_snapshots_sync, get_monitors, get_monitors_sync,
    parse_monitor_refresh_rate, parse_monitors_json, MonitorSnapshot,
};
pub use socket::{
    connect, is_bar_event, is_monitor_event, socket_path, watch, watch_filtered, ConnectError,
};

use serde::Deserialize;
use std::collections::HashSet;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream as StdUnixStream;
use std::path::PathBuf;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

#[derive(Deserialize)]
struct WorkspaceInfo {
    id: i32,
    windows: u32,
}

fn request_socket_path() -> Option<PathBuf> {
    let signature = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").ok()?;
    Some(
        PathBuf::from(runtime_dir)
            .join("hypr")
            .join(signature)
            .join(".socket.sock"),
    )
}

pub(crate) fn query_hyprland_socket_sync(req: &str) -> Option<String> {
    let path = request_socket_path()?;
    let mut stream = StdUnixStream::connect(path).ok()?;
    stream.write_all(req.as_bytes()).ok()?;

    let mut response = String::new();
    stream.read_to_string(&mut response).ok()?;
    Some(response)
}

pub fn parse_occupied_workspaces(json: &str) -> HashSet<u32> {
    let Ok(workspaces) = serde_json::from_str::<Vec<WorkspaceInfo>>(json) else {
        return HashSet::new();
    };
    workspaces
        .into_iter()
        .filter(|ws| ws.id > 0 && ws.windows > 0)
        .map(|ws| ws.id as u32)
        .collect()
}

pub fn get_occupied_workspaces_sync() -> HashSet<u32> {
    query_hyprland_socket_sync("j/workspaces")
        .map(|json| parse_occupied_workspaces(&json))
        .unwrap_or_default()
}

pub async fn get_occupied_workspaces() -> HashSet<u32> {
    request("j/workspaces")
        .await
        .map(|json| parse_occupied_workspaces(&json))
        .unwrap_or_default()
}

pub(crate) async fn request(req: &str) -> std::io::Result<String> {
    let path = request_socket_path().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "Hyprland is not running")
    })?;
    let mut stream = UnixStream::connect(path).await?;
    stream.write_all(req.as_bytes()).await?;
    stream.flush().await?;

    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    Ok(response)
}

pub(crate) async fn run_dispatch(argument: &str) -> std::io::Result<()> {
    let reply = request(&format!("/dispatch {argument}")).await?;
    match reply.trim() {
        "ok" => Ok(()),
        other => Err(std::io::Error::other(format!("hyprland: {other}"))),
    }
}

pub async fn dispatch_workspace(id: u32) -> std::io::Result<()> {
    match run_dispatch(&format!("hl.dsp.focus({{ workspace = \"{id}\" }})")).await {
        Ok(()) => Ok(()),
        Err(_) => run_dispatch(&format!("workspace {id}")).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_occupied_workspaces_ignoring_empty_and_special() {
        let json = r#"[
            {"id": -99, "windows": 2},
            {"id": 1, "windows": 3},
            {"id": 2, "windows": 0},
            {"id": 6, "windows": 1}
        ]"#;
        let occupied = parse_occupied_workspaces(json);
        assert!(occupied.contains(&1));
        assert!(!occupied.contains(&2));
        assert!(occupied.contains(&6));
        assert_eq!(occupied.len(), 2);
    }

    #[test]
    fn parses_monitor_refresh_rate_with_clamp() {
        let json = r#"[
            {"id": 0, "name": "DP-1", "refreshRate": 165.0, "activeWorkspace": {"id": 1}},
            {"id": 1, "name": "eDP-1", "refreshRate": 60.0, "activeWorkspace": {"id": 2}},
            {"id": 2, "name": "HDMI-A-1", "refreshRate": 0.0, "activeWorkspace": {"id": 3}}
        ]"#;
        assert_eq!(parse_monitor_refresh_rate(json, "DP-1"), Some(165.0));
        assert_eq!(parse_monitor_refresh_rate(json, "eDP-1"), Some(60.0));
        assert_eq!(parse_monitor_refresh_rate(json, "HDMI-A-1"), None);
        assert_eq!(parse_monitor_refresh_rate(json, "UNKNOWN"), None);
    }
}
