use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use super::wpctl::run_cmd;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VolumeTarget {
    DefaultSink,
    DefaultSource,
    Node(u32),
}

impl VolumeTarget {
    fn wpctl_id(&self) -> String {
        match self {
            Self::DefaultSink => "@DEFAULT_AUDIO_SINK@".to_string(),
            Self::DefaultSource => "@DEFAULT_AUDIO_SOURCE@".to_string(),
            Self::Node(id) => id.to_string(),
        }
    }
}

#[derive(Default)]
struct PendingVolume {
    latest: Option<(f32, bool)>,
    running: bool,
}

fn volume_queue() -> &'static Mutex<HashMap<VolumeTarget, PendingVolume>> {
    static QUEUE: OnceLock<Mutex<HashMap<VolumeTarget, PendingVolume>>> = OnceLock::new();
    QUEUE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn claim_volume_slot(target: &VolumeTarget, clamped: f32, unmute: bool) -> bool {
    let mut map = volume_queue().lock().unwrap_or_else(|e| e.into_inner());
    let entry = map.entry(target.clone()).or_default();
    entry.latest = Some((clamped, unmute));
    if entry.running {
        false
    } else {
        entry.running = true;
        true
    }
}

fn take_next_volume(target: &VolumeTarget) -> Option<(f32, bool)> {
    let mut map = volume_queue().lock().unwrap_or_else(|e| e.into_inner());
    let entry = map.get_mut(target)?;
    let next = entry.latest.take();
    if next.is_none() {
        entry.running = false;
    }
    next
}

fn drain_volume_queue(target: VolumeTarget, id_str: String) -> Result<(), String> {
    let mut last_ok = true;
    while let Some((vol, do_unmute)) = take_next_volume(&target) {
        if do_unmute {
            let _ = run_cmd("wpctl", &["set-mute", &id_str, "0"]);
        }
        let val_str = format!("{vol:.2}");
        last_ok = run_cmd("wpctl", &["set-volume", &id_str, &val_str]).is_some();
    }
    if last_ok {
        Ok(())
    } else {
        Err("Failed to set PipeWire volume".to_string())
    }
}

async fn apply_volume_latest(
    target: VolumeTarget,
    fraction: f32,
    unmute: bool,
) -> Result<(), String> {
    let clamped = fraction.clamp(0.0, 1.5);
    if !claim_volume_slot(&target, clamped, unmute) {
        return Ok(());
    }
    let id_str = target.wpctl_id();
    tokio::task::spawn_blocking(move || drain_volume_queue(target, id_str))
        .await
        .map_err(|e| e.to_string())?
}

async fn run_wpctl_blocking(args: Vec<String>, err_msg: &'static str) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        run_cmd("wpctl", &refs)
            .map(|_| ())
            .ok_or_else(|| err_msg.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

pub async fn set_output_volume(fraction: f32, unmute: bool) -> Result<(), String> {
    apply_volume_latest(VolumeTarget::DefaultSink, fraction, unmute).await
}

pub async fn toggle_output_mute() -> Result<(), String> {
    run_wpctl_blocking(
        vec![
            "set-mute".into(),
            "@DEFAULT_AUDIO_SINK@".into(),
            "toggle".into(),
        ],
        "Failed to toggle output mute",
    )
    .await
}

pub async fn set_input_volume(fraction: f32, unmute: bool) -> Result<(), String> {
    apply_volume_latest(VolumeTarget::DefaultSource, fraction, unmute).await
}

pub async fn toggle_input_mute() -> Result<(), String> {
    run_wpctl_blocking(
        vec![
            "set-mute".into(),
            "@DEFAULT_AUDIO_SOURCE@".into(),
            "toggle".into(),
        ],
        "Failed to toggle microphone mute",
    )
    .await
}

pub async fn set_default_device(node_id: u32) -> Result<(), String> {
    run_wpctl_blocking(
        vec!["set-default".into(), node_id.to_string()],
        "Failed to switch PipeWire default device",
    )
    .await
}

pub async fn set_stream_volume(node_id: u32, fraction: f32, unmute: bool) -> Result<(), String> {
    apply_volume_latest(VolumeTarget::Node(node_id), fraction, unmute).await
}

pub async fn toggle_stream_mute(node_id: u32) -> Result<(), String> {
    run_wpctl_blocking(
        vec!["set-mute".into(), node_id.to_string(), "toggle".into()],
        "Failed to toggle app mute",
    )
    .await
}
