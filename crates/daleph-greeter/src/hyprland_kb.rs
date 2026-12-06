use crate::KeyboardLayout;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub fn apply_layouts_to_hyprland(layouts: &[KeyboardLayout]) {
    if layouts.is_empty() {
        return;
    }
    let lay_str = layouts
        .iter()
        .map(|l| l.layout.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let var_str = layouts
        .iter()
        .map(|l| l.variant.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let _ = hypr_cmd(&format!("keyword input:kb_layout {lay_str}"));
    if layouts.iter().any(|l| !l.variant.is_empty()) {
        let _ = hypr_cmd(&format!("keyword input:kb_variant {var_str}"));
    } else {
        let _ = hypr_cmd("keyword input:kb_variant ");
    }
    let _ = switch_hyprland_layout(0);
}

pub fn switch_hyprland_layout(index: usize) -> Result<(), String> {
    let _ = hypr_cmd(&format!("switchxkblayout all {index}"))?;
    Ok(())
}

pub(crate) fn hypr_devices_json() -> Option<String> {
    hypr_cmd("j/devices").ok()
}

pub fn query_active_hyprland_layout() -> Option<String> {
    let raw = hypr_devices_json()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let kbs = val.get("keyboards")?.as_array()?;
    let main_kb = kbs
        .iter()
        .find(|k| k.get("main").and_then(|v| v.as_bool()) == Some(true));
    main_kb
        .or_else(|| kbs.first())
        .and_then(|k| k.get("active_keymap"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
}

fn hypr_cmd(cmd: &str) -> Result<String, String> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").map_err(|_| "no XDG_RUNTIME_DIR".to_string())?;
    let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE")
        .map_err(|_| "Hyprland not running".to_string())?;
    let path = format!("{runtime}/hypr/{sig}/.socket.sock");
    let mut stream = UnixStream::connect(path).map_err(|e| format!("hypr sock: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    stream
        .write_all(cmd.as_bytes())
        .map_err(|e| format!("hypr write: {e}"))?;
    let mut buf = String::new();
    let _ = stream.read_to_string(&mut buf);
    Ok(buf)
}
