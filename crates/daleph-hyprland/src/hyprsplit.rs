use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HyprsplitWorkspace {
    pub local: u32,
    pub global: u32,
    pub windows: u32,
    pub active: bool,
    pub occupied: bool,
    pub urgent: bool,
    pub persistent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HyprsplitMonitor {
    pub id: i64,
    pub slot: u32,
    pub name: String,
    pub focused: bool,
    pub range_start: u32,
    pub range_end: u32,
    pub active_local: u32,
    pub active_global: u32,
    pub workspaces: Vec<HyprsplitWorkspace>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HyprsplitState {
    pub version: u32,
    pub count: u32,
    pub focused_monitor: String,
    pub monitors: Vec<HyprsplitMonitor>,
}

impl HyprsplitState {
    pub fn monitor(&self, name: &str) -> Option<&HyprsplitMonitor> {
        self.monitors.iter().find(|m| m.name == name)
    }
}

pub fn parse_hyprsplit_state(json: &str) -> Option<HyprsplitState> {
    let state = serde_json::from_str::<HyprsplitState>(json).ok()?;
    (state.count > 0).then_some(state)
}

pub fn get_hyprsplit_state_sync() -> Option<HyprsplitState> {
    crate::query_hyprland_socket_sync("j/hyprsplit status")
        .and_then(|json| parse_hyprsplit_state(&json))
}

pub async fn get_hyprsplit_state() -> Option<HyprsplitState> {
    crate::request("j/hyprsplit status")
        .await
        .ok()
        .and_then(|json| parse_hyprsplit_state(&json))
}

pub async fn dispatch_split_workspace(monitor: &str, local: u32) -> std::io::Result<()> {
    let reply = crate::request(&format!(
        "hyprsplit dispatch workspace monitor:{monitor}:{local}"
    ))
    .await?;
    match reply.trim() {
        "ok" => Ok(()),
        other => Err(std::io::Error::other(format!("hyprsplit: {other}"))),
    }
}

pub async fn dispatch_workspace_for_monitor(
    monitor: Option<&str>,
    local: u32,
    raw_id: u32,
    use_hyprsplit: bool,
) -> std::io::Result<()> {
    if use_hyprsplit {
        if let Some(name) = monitor.filter(|n| !n.is_empty() && *n != "default") {
            if dispatch_split_workspace(name, local).await.is_ok() {
                return Ok(());
            }
        }
    }
    crate::dispatch_workspace(raw_id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hyprsplit_state_and_rejects_invalid_replies() {
        let json = r#"{
            "version": 1,
            "count": 5,
            "focused_monitor": "DP-1",
            "monitors": [{
                "id": 0,
                "slot": 1,
                "name": "DP-1",
                "focused": true,
                "range_start": 6,
                "range_end": 10,
                "active_local": 2,
                "active_global": 7,
                "workspaces": [
                    {"local": 1, "global": 6, "windows": 0, "active": false, "occupied": false, "urgent": false, "persistent": true},
                    {"local": 2, "global": 7, "windows": 2, "active": true, "occupied": true, "urgent": false, "persistent": true},
                    {"local": 3, "global": 8, "windows": 1, "active": false, "occupied": true, "urgent": true, "persistent": true}
                ]
            }]
        }"#;
        let state = parse_hyprsplit_state(json).expect("valid hyprsplit state");
        assert_eq!(state.count, 5);
        let mon = state.monitor("DP-1").expect("monitor DP-1");
        assert_eq!(mon.slot, 1);
        assert_eq!(mon.active_global, 7);
        assert!(mon.workspaces[1].occupied);
        assert!(mon.workspaces[2].urgent);

        assert!(parse_hyprsplit_state("unknown request").is_none());
        assert!(parse_hyprsplit_state(r#"{"error":"unknown command"}"#).is_none());
        assert!(parse_hyprsplit_state(
            r#"{"version":1,"count":0,"focused_monitor":"","monitors":[]}"#
        )
        .is_none());
    }
}
