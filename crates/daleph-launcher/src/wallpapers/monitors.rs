use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::time::Duration;

pub fn detect_monitors() -> Vec<String> {
    let via_socket = query_hyprland_socket("j/monitors")
        .map(|raw| parse_hyprland_monitors_json(&raw))
        .unwrap_or_default();
    if !via_socket.is_empty() {
        return via_socket;
    }
    let via_ctl = run_stdout("hyprctl", &["monitors", "-j"])
        .map(|raw| parse_hyprland_monitors_json(&raw))
        .unwrap_or_default();
    if !via_ctl.is_empty() {
        return via_ctl;
    }
    run_stdout("awww", &["query"])
        .map(|raw| parse_awww_query_outputs(&raw))
        .unwrap_or_default()
}

fn query_hyprland_socket(command: &str) -> Option<String> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").ok()?;
    let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    let sock_path = format!("{runtime}/hypr/{sig}/.socket.sock");
    let mut stream = UnixStream::connect(sock_path).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    stream.write_all(command.as_bytes()).ok()?;
    let mut buf = String::new();
    let _ = stream.read_to_string(&mut buf);
    Some(buf)
}

fn run_stdout(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

pub(crate) fn parse_hyprland_monitors_json(raw: &str) -> Vec<String> {
    let Ok(serde_json::Value::Array(arr)) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for item in arr {
        if let Some(name) = item.get("name").and_then(|v| v.as_str()) {
            push_unique(&mut names, name);
        }
    }
    names
}

pub(crate) fn parse_awww_query_outputs(raw: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in raw.lines() {
        let stripped = line.trim().trim_start_matches(':').trim_start();
        let Some((cand, _rest)) = stripped.split_once(':') else {
            continue;
        };
        let name = cand.trim();
        let lower = name.to_ascii_lowercase();
        if !name.is_empty() && !matches!(lower.as_str(), "error" | "warn" | "warning") {
            push_unique(&mut names, name);
        }
    }
    names
}

fn push_unique(out: &mut Vec<String>, candidate: &str) {
    let trimmed = candidate.trim();
    if !trimmed.is_empty() && !out.iter().any(|existing| existing == trimmed) {
        out.push(trimmed.to_string());
    }
}
