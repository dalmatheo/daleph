#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    WorkspaceActivated(u32),
    WorkspaceCreated(u32),
    WorkspaceDestroyed(u32),
    WorkspaceMoved {
        workspace: u32,
        monitor: String,
    },
    MonitorAdded(String),
    MonitorRemoved(String),
    MonitorFocused {
        monitor: String,
        workspace: String,
    },
    ActiveWindowChanged {
        class: String,
        title: String,
    },
    WindowOpened {
        address: String,
        workspace: String,
        class: String,
    },
    WindowClosed {
        address: String,
    },
    WindowMoved {
        address: String,
        workspace: String,
    },
    HyprsplitChanged {
        reason: String,
        monitor: String,
        slot: u32,
        active_local: u32,
        active_global: u32,
    },
    Other {
        name: String,
        payload: String,
    },
}

impl Event {
    pub fn parse_line(line: &str) -> Option<Event> {
        let (name, payload) = line.trim().split_once(">>")?;
        match name {
            "workspace" | "workspacev2" => {
                parse_workspace_id(payload).map(Event::WorkspaceActivated)
            }
            "createworkspace" | "createworkspacev2" => {
                parse_workspace_id(payload).map(Event::WorkspaceCreated)
            }
            "destroyworkspace" | "destroyworkspacev2" => {
                parse_workspace_id(payload).map(Event::WorkspaceDestroyed)
            }
            "activewindow" => Some(parse_active_window(payload)),
            "openwindow" => Some(parse_open_window(payload)),
            "closewindow" => Some(Event::WindowClosed {
                address: payload.trim().to_string(),
            }),
            "movewindow" | "movewindowv2" => Some(parse_window_moved(payload)),
            "moveworkspace" | "moveworkspacev2" => parse_workspace_moved(name, payload),
            "hyprsplit" => parse_hyprsplit_changed(payload),
            _ => parse_monitor_or_other_event(name, payload),
        }
    }
}

fn parse_monitor_or_other_event(name: &str, payload: &str) -> Option<Event> {
    Some(match name {
        "focusedmon" | "focusedmonv2" => parse_monitor_focused(payload),
        "monitoradded" => Event::MonitorAdded(payload.trim().to_string()),
        "monitoraddedv2" => parse_monitor_v2(payload, Event::MonitorAdded),
        "monitorremoved" => Event::MonitorRemoved(payload.trim().to_string()),
        "monitorremovedv2" => parse_monitor_v2(payload, Event::MonitorRemoved),
        other => Event::Other {
            name: other.to_string(),
            payload: payload.to_string(),
        },
    })
}

fn parse_workspace_id(payload: &str) -> Option<u32> {
    payload
        .split(',')
        .next()
        .unwrap_or(payload)
        .trim()
        .parse()
        .ok()
}

fn parse_active_window(payload: &str) -> Event {
    let mut parts = payload.splitn(2, ',');
    Event::ActiveWindowChanged {
        class: parts.next().unwrap_or_default().to_string(),
        title: parts.next().unwrap_or_default().to_string(),
    }
}

fn parse_open_window(payload: &str) -> Event {
    let mut parts = payload.splitn(4, ',');
    Event::WindowOpened {
        address: parts.next().unwrap_or_default().to_string(),
        workspace: parts.next().unwrap_or_default().to_string(),
        class: parts.next().unwrap_or_default().to_string(),
    }
}

fn parse_window_moved(payload: &str) -> Event {
    let mut parts = payload.splitn(3, ',');
    Event::WindowMoved {
        address: parts.next().unwrap_or_default().to_string(),
        workspace: parts.next().unwrap_or_default().trim().to_string(),
    }
}

fn parse_monitor_focused(payload: &str) -> Event {
    let mut parts = payload.splitn(2, ',');
    Event::MonitorFocused {
        monitor: parts.next().unwrap_or_default().to_string(),
        workspace: parts.next().unwrap_or_default().trim().to_string(),
    }
}

fn parse_monitor_v2(payload: &str, ctor: fn(String) -> Event) -> Event {
    let name = payload.split(',').nth(1).unwrap_or(payload).trim();
    ctor(name.to_string())
}

fn parse_workspace_moved(name: &str, payload: &str) -> Option<Event> {
    let mut parts = payload.split(',');
    let workspace = parts.next()?.trim().parse().ok()?;
    let monitor = if name == "moveworkspacev2" {
        parts.nth(1).unwrap_or_default().trim().to_string()
    } else {
        parts.next().unwrap_or_default().trim().to_string()
    };
    Some(Event::WorkspaceMoved { workspace, monitor })
}

fn parse_hyprsplit_changed(payload: &str) -> Option<Event> {
    let mut parts = payload.splitn(5, ',');
    Some(Event::HyprsplitChanged {
        reason: parts.next()?.trim().to_string(),
        monitor: parts.next()?.trim().to_string(),
        slot: parts.next()?.trim().parse().ok()?,
        active_local: parts.next()?.trim().parse().ok()?,
        active_global: parts.next()?.trim().parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_workspace_and_window_events() {
        assert_eq!(
            Event::parse_line("workspacev2>>3,3"),
            Some(Event::WorkspaceActivated(3))
        );
        assert_eq!(
            Event::parse_line("destroyworkspacev2>>4,4"),
            Some(Event::WorkspaceDestroyed(4))
        );
        assert_eq!(
            Event::parse_line("movewindowv2>>abc123,2,2"),
            Some(Event::WindowMoved {
                address: "abc123".into(),
                workspace: "2".into()
            })
        );
        assert_eq!(
            Event::parse_line("focusedmonv2>>HDMI-A-1,6"),
            Some(Event::MonitorFocused {
                monitor: "HDMI-A-1".into(),
                workspace: "6".into()
            })
        );
        assert_eq!(Event::parse_line("garbage-without-delimiter"), None);
    }

    #[test]
    fn parses_monitor_and_moveworkspace_events() {
        assert_eq!(
            Event::parse_line("monitoradded>>DP-2"),
            Some(Event::MonitorAdded("DP-2".into()))
        );
        assert_eq!(
            Event::parse_line("monitoraddedv2>>2,HDMI-A-1,Dell U2723QE"),
            Some(Event::MonitorAdded("HDMI-A-1".into()))
        );
        assert_eq!(
            Event::parse_line("monitorremoved>>DP-2"),
            Some(Event::MonitorRemoved("DP-2".into()))
        );
        assert_eq!(
            Event::parse_line("monitorremovedv2>>2,HDMI-A-1,Dell U2723QE"),
            Some(Event::MonitorRemoved("HDMI-A-1".into()))
        );
        assert_eq!(
            Event::parse_line("moveworkspace>>6,HDMI-A-1"),
            Some(Event::WorkspaceMoved {
                workspace: 6,
                monitor: "HDMI-A-1".into()
            })
        );
        assert_eq!(
            Event::parse_line("moveworkspacev2>>6,6,HDMI-A-1"),
            Some(Event::WorkspaceMoved {
                workspace: 6,
                monitor: "HDMI-A-1".into()
            })
        );
        assert_eq!(
            Event::parse_line("hyprsplit>>workspace_active,DP-1,1,2,7"),
            Some(Event::HyprsplitChanged {
                reason: "workspace_active".into(),
                monitor: "DP-1".into(),
                slot: 1,
                active_local: 2,
                active_global: 7
            })
        );
        assert_eq!(Event::parse_line("hyprsplit>>bad"), None);
    }
}
