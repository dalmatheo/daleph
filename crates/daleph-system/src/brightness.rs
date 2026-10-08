use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use zbus::Proxy;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BrightnessStatus {
    pub available: bool,
    pub device: Option<String>,
    pub percent: f32,
    pub max: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeyboardBacklightStatus {
    pub available: bool,
    pub device: Option<String>,
    pub current: u32,
    pub max: u32,
}

impl KeyboardBacklightStatus {
    pub fn percent(&self) -> f32 {
        if self.max == 0 {
            0.0
        } else {
            ((self.current as f32 / self.max as f32) * 100.0).clamp(0.0, 100.0)
        }
    }
}

fn read_u32(path: &Path) -> Option<u32> {
    std::fs::read_to_string(path)
        .ok()?
        .trim()
        .parse::<u32>()
        .ok()
}

struct SysfsBacklight {
    device: String,
    brightness_path: PathBuf,
    max: u32,
}

fn probe_sysfs_backlight(entry: &std::fs::DirEntry) -> Option<SysfsBacklight> {
    let device = entry.file_name().to_str()?.to_string();
    let path = entry.path();
    let brightness_path = path.join("brightness");
    let max = read_u32(&path.join("max_brightness")).filter(|&m| m > 0)?;
    read_u32(&brightness_path)?;
    Some(SysfsBacklight {
        device,
        brightness_path,
        max,
    })
}

fn display_device() -> Option<&'static SysfsBacklight> {
    static DEV: OnceLock<Option<SysfsBacklight>> = OnceLock::new();
    DEV.get_or_init(|| {
        let entries = std::fs::read_dir(Path::new("/sys/class/backlight")).ok()?;
        entries
            .flatten()
            .find_map(|entry| probe_sysfs_backlight(&entry))
    })
    .as_ref()
}

fn keyboard_device() -> Option<&'static SysfsBacklight> {
    static DEV: OnceLock<Option<SysfsBacklight>> = OnceLock::new();
    DEV.get_or_init(|| {
        let entries = std::fs::read_dir(Path::new("/sys/class/leds")).ok()?;
        let mut candidates: Vec<SysfsBacklight> = entries
            .flatten()
            .filter_map(|entry| probe_sysfs_backlight(&entry))
            .filter(|dev| dev.device.to_ascii_lowercase().contains("kbd_backlight"))
            .collect();

        candidates.sort_by_key(|c| (!c.device.starts_with("platform::"), c.device.clone()));
        candidates.into_iter().next()
    })
    .as_ref()
}

pub async fn snapshot() -> BrightnessStatus {
    let Some(dev) = display_device() else {
        return BrightnessStatus::default();
    };
    let Some(cur) = read_u32(&dev.brightness_path) else {
        return BrightnessStatus::default();
    };
    let percent = ((cur as f32 / dev.max as f32) * 100.0).clamp(0.0, 100.0);
    BrightnessStatus {
        available: true,
        device: Some(dev.device.clone()),
        percent,
        max: dev.max,
    }
}

pub async fn snapshot_keyboard() -> KeyboardBacklightStatus {
    let Some(dev) = keyboard_device() else {
        return KeyboardBacklightStatus::default();
    };
    let Some(cur) = read_u32(&dev.brightness_path) else {
        return KeyboardBacklightStatus::default();
    };
    KeyboardBacklightStatus {
        available: true,
        device: Some(dev.device.clone()),
        current: cur.min(dev.max),
        max: dev.max,
    }
}

#[derive(Default)]
struct PendingWrite {
    latest: Option<(String, u32)>,
    running: bool,
}

fn display_queue() -> &'static Mutex<PendingWrite> {
    static QUEUE: OnceLock<Mutex<PendingWrite>> = OnceLock::new();
    QUEUE.get_or_init(|| Mutex::new(PendingWrite::default()))
}

fn keyboard_queue() -> &'static Mutex<PendingWrite> {
    static QUEUE: OnceLock<Mutex<PendingWrite>> = OnceLock::new();
    QUEUE.get_or_init(|| Mutex::new(PendingWrite::default()))
}

async fn write_via_logind(subsystem: &str, device: &str, target: u32) -> bool {
    let Ok(conn) = crate::system_bus().await else {
        return false;
    };
    let Ok(proxy) = Proxy::new(
        &conn,
        "org.freedesktop.login1",
        "/org/freedesktop/login1/session/auto",
        "org.freedesktop.login1.Session",
    )
    .await
    else {
        return false;
    };
    proxy
        .call::<_, _, ()>("SetBrightness", &(subsystem, device, target))
        .await
        .is_ok()
}

async fn write_logind_or_sysfs(subsystem: &str, device: &str, target: u32) -> Result<(), String> {
    if write_via_logind(subsystem, device, target).await {
        return Ok(());
    }

    let path = Path::new("/sys/class")
        .join(subsystem)
        .join(device)
        .join("brightness");
    std::fs::write(path, target.to_string()).map_err(|e| format!("Could not set brightness: {e}"))
}

fn claim_pending_write(queue: &Mutex<PendingWrite>, device: String, target: u32) -> bool {
    let mut q = queue.lock().unwrap_or_else(|e| e.into_inner());
    q.latest = Some((device, target));
    if q.running {
        false
    } else {
        q.running = true;
        true
    }
}

fn take_pending_write(queue: &Mutex<PendingWrite>) -> Option<(String, u32)> {
    let mut q = queue.lock().unwrap_or_else(|e| e.into_inner());
    let next = q.latest.take();
    if next.is_none() {
        q.running = false;
    }
    next
}

async fn enqueue_write(
    queue: &'static Mutex<PendingWrite>,
    subsystem: &'static str,
    device: String,
    target: u32,
) -> Result<(), String> {
    if !claim_pending_write(queue, device, target) {
        return Ok(());
    }

    let mut last_res = Ok(());
    while let Some((dev, val)) = take_pending_write(queue) {
        last_res = write_logind_or_sysfs(subsystem, &dev, val).await;
    }
    last_res
}

pub async fn set_percent(device: String, max: u32, percent: f32) -> Result<(), String> {
    let clamped = percent.clamp(5.0, 100.0);
    let target = ((clamped / 100.0) * max as f32)
        .round()
        .clamp(1.0, max as f32) as u32;
    enqueue_write(display_queue(), "backlight", device, target).await
}

pub async fn set_keyboard_level(device: String, max: u32, level: u32) -> Result<(), String> {
    let target = level.min(max);
    enqueue_write(keyboard_queue(), "leds", device, target).await
}
