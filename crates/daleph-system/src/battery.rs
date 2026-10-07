use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryStatus {
    pub percent: u8,
    pub charging: bool,
    pub full: bool,
}

struct BatteryPaths {
    capacity: PathBuf,
    status: PathBuf,
}

fn battery_paths() -> Option<&'static BatteryPaths> {
    static PATHS: OnceLock<Option<BatteryPaths>> = OnceLock::new();
    PATHS
        .get_or_init(|| {
            let entries = std::fs::read_dir(Path::new("/sys/class/power_supply")).ok()?;
            for entry in entries.flatten() {
                let name = entry.file_name();
                if name.to_string_lossy().starts_with("BAT") {
                    let path = entry.path();
                    return Some(BatteryPaths {
                        capacity: path.join("capacity"),
                        status: path.join("status"),
                    });
                }
            }
            None
        })
        .as_ref()
}

pub async fn snapshot() -> Option<BatteryStatus> {
    let paths = battery_paths()?;
    let cap = std::fs::read_to_string(&paths.capacity)
        .ok()?
        .trim()
        .parse::<u8>()
        .ok()?
        .min(100);
    let status = std::fs::read_to_string(&paths.status)
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    Some(BatteryStatus {
        percent: cap,
        charging: status == "charging",
        full: status == "full",
    })
}
