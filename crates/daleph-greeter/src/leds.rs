use crate::hyprland_kb::hypr_devices_json;
use serde_json::Value;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LockIndicators {
    pub caps_lock: bool,
    pub num_lock: bool,
}

pub fn read_lock_indicators() -> LockIndicators {
    hypr_devices_json()
        .and_then(|raw| parse_hyprland_locks(&raw))
        .unwrap_or_else(|| read_sysfs_locks(Path::new("/sys/class/leds")))
}

pub fn parse_hyprland_locks(raw: &str) -> Option<LockIndicators> {
    let val: Value = serde_json::from_str(raw).ok()?;
    let kbs = val.get("keyboards")?.as_array()?;
    if kbs.is_empty() {
        return None;
    }
    if let Some(main_kb) = kbs.iter().find(|k| kb_flag(k, "main")) {
        return Some(LockIndicators {
            caps_lock: kb_flag(main_kb, "capsLock"),
            num_lock: kb_flag(main_kb, "numLock"),
        });
    }
    Some(LockIndicators {
        caps_lock: kbs.iter().any(|k| kb_flag(k, "capsLock")),
        num_lock: kbs.iter().any(|k| kb_flag(k, "numLock")),
    })
}

fn kb_flag(kb: &Value, key: &str) -> bool {
    kb.get(key).and_then(Value::as_bool) == Some(true)
}

pub fn read_sysfs_locks(dir: &Path) -> LockIndicators {
    let Ok(entries) = fs::read_dir(dir) else {
        return LockIndicators::default();
    };
    let mut locks = LockIndicators::default();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let lossy = name.to_string_lossy();
        let target = if lossy.ends_with("::capslock") {
            &mut locks.caps_lock
        } else if lossy.ends_with("::numlock") {
            &mut locks.num_lock
        } else {
            continue;
        };
        if !*target && led_is_active(&entry.path()) {
            *target = true;
        }
    }
    locks
}

fn led_is_active(led_dir: &Path) -> bool {
    fs::read_to_string(led_dir.join("brightness"))
        .ok()
        .is_some_and(|raw| parse_led_brightness(&raw))
}

pub fn parse_led_brightness(raw: &str) -> bool {
    raw.trim().parse::<u32>().is_ok_and(|v| v > 0)
}
