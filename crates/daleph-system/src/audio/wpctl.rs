use std::process::{Command, Stdio};

use super::pw_dump::parse_pw_dump;
use super::types::{AudioStatus, AudioStream};

pub(super) fn run_cmd(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin)
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

pub(super) async fn run_cmd_async(bin: &str, args: &[&str]) -> Option<String> {
    let out = tokio::process::Command::new(bin)
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .await
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

pub(super) fn parse_wpctl_volume(raw: &str) -> Option<(f32, bool)> {
    let rest = raw.trim().strip_prefix("Volume:")?.trim();
    let mut parts = rest.split_whitespace();
    let vol = parts.next()?.parse::<f32>().ok()?.clamp(0.0, 1.5);
    let muted = rest.contains("[MUTED]");
    Some((vol, muted))
}

async fn resolve_stream_volumes(raw_streams: Vec<(AudioStream, bool)>) -> Vec<AudioStream> {
    let mut streams = Vec::with_capacity(raw_streams.len());
    for (mut stream, has_vol) in raw_streams {
        if !has_vol {
            let id_str = stream.id.to_string();
            if let Some((vol, muted)) = run_cmd_async("wpctl", &["get-volume", &id_str])
                .await
                .and_then(|s| parse_wpctl_volume(&s))
            {
                stream.volume = vol;
                stream.muted = muted;
            }
        }
        streams.push(stream);
    }
    streams
}

async fn build_status(
    graph: super::pw_dump::PwGraph,
    wp_out: Option<(f32, bool)>,
    wp_in: Option<(f32, bool)>,
) -> AudioStatus {
    let (out_vol, out_muted) = wp_out.or(graph.default_sink_vol).unwrap_or((0.0, false));
    let (in_vol, in_muted) = wp_in.or(graph.default_source_vol).unwrap_or((0.0, false));
    let streams = resolve_stream_volumes(graph.streams).await;

    AudioStatus {
        available: true,
        output_volume: out_vol.clamp(0.0, 1.5),
        output_muted: out_muted,
        input_volume: in_vol.clamp(0.0, 1.5),
        input_muted: in_muted,
        sinks: graph.sinks,
        sources: graph.sources,
        streams,
    }
}

pub async fn snapshot() -> AudioStatus {
    let (pw_raw, wp_out_raw, wp_in_raw) = tokio::join!(
        run_cmd_async("pw-dump", &["--no-colors"]),
        run_cmd_async("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]),
        run_cmd_async("wpctl", &["get-volume", "@DEFAULT_AUDIO_SOURCE@"]),
    );

    let pw_graph = pw_raw.and_then(|raw| parse_pw_dump(&raw));
    let wp_out = wp_out_raw.and_then(|s| parse_wpctl_volume(&s));
    let wp_in = wp_in_raw.and_then(|s| parse_wpctl_volume(&s));

    if wp_out.is_none() && pw_graph.is_none() {
        return AudioStatus::default();
    }
    build_status(pw_graph.unwrap_or_default(), wp_out, wp_in).await
}
