use serde_json::Value;

use super::pw_schema::{PwNodeInfo, PwNodeProps, PwObject};
use super::types::{AudioDevice, AudioStream};

#[derive(Debug, Default)]
pub(super) struct PwGraph {
    pub default_sink_vol: Option<(f32, bool)>,
    pub default_source_vol: Option<(f32, bool)>,
    pub sinks: Vec<AudioDevice>,
    pub sources: Vec<AudioDevice>,
    pub streams: Vec<(AudioStream, bool)>, // (stream, has_explicit_props_volume)
}

fn metadata_entry_name(val: &Value) -> Option<String> {
    if let Some(name) = val.get("name").and_then(Value::as_str) {
        return Some(name.to_string());
    }
    let parsed: Value = serde_json::from_str(val.as_str()?).ok()?;
    parsed
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn cubic_to_linear(raw: f64) -> f32 {
    (raw.clamp(0.0, 3.375).cbrt() as f32).clamp(0.0, 1.5)
}

fn extract_node_props_volume(info: &PwNodeInfo) -> (f32, bool, bool) {
    let Some(params) = info.params.as_ref() else {
        return (1.0, false, false);
    };
    let mut volume: Option<f32> = None;
    let mut muted = false;

    for prop in &params.props {
        if let Some(m) = prop.mute {
            muted = m;
        }
        if let Some(channels) = prop.channel_volumes.as_ref().filter(|c| !c.is_empty()) {
            let avg = channels.iter().sum::<f64>() / channels.len() as f64;
            volume = Some(cubic_to_linear(avg));
        } else if volume.is_none() {
            if let Some(v) = prop.volume {
                volume = Some(cubic_to_linear(v));
            }
        }
    }

    match volume {
        Some(v) => (v, muted, true),
        None => (1.0, muted, false),
    }
}

fn trimmed_non_empty(opt: Option<&str>) -> Option<&str> {
    opt.map(str::trim).filter(|s| !s.is_empty())
}

fn clean_media_name(app_name: &str, raw: Option<&str>) -> Option<String> {
    let media = raw?.trim();
    if media.is_empty() || media.eq_ignore_ascii_case(app_name) {
        return None;
    }
    let lower = media.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "audiostream" | "audio stream" | "playback" | "playback stream" | "output"
    ) {
        return None;
    }
    Some(media.to_string())
}

fn extract_default_routes(items: &[PwObject]) -> (String, String) {
    let (mut def_sink, mut cfg_sink, mut def_src, mut cfg_src) = (None, None, None, None);
    for item in items {
        if item.obj_type != "PipeWire:Interface:Metadata"
            || item.props.as_ref().and_then(|p| p.metadata_name.as_deref()) != Some("default")
        {
            continue;
        }
        for entry in &item.metadata {
            match entry.key.as_str() {
                "default.audio.sink" => def_sink = metadata_entry_name(&entry.value),
                "default.configured.audio.sink" => cfg_sink = metadata_entry_name(&entry.value),
                "default.audio.source" => def_src = metadata_entry_name(&entry.value),
                "default.configured.audio.source" => cfg_src = metadata_entry_name(&entry.value),
                _ => {}
            }
        }
    }
    (
        def_sink.or(cfg_sink).unwrap_or_default(),
        def_src.or(cfg_src).unwrap_or_default(),
    )
}

fn parse_device_node(
    id: u32,
    info: &PwNodeInfo,
    props: &PwNodeProps,
    default_name: &str,
    fallback_desc: &str,
) -> (AudioDevice, Option<(f32, bool)>) {
    let name = trimmed_non_empty(props.node_name.as_deref())
        .unwrap_or("")
        .to_string();
    let description = trimmed_non_empty(props.node_description.as_deref())
        .or_else(|| trimmed_non_empty(props.node_nick.as_deref()))
        .or_else(|| (!name.is_empty()).then_some(name.as_str()))
        .unwrap_or(fallback_desc)
        .to_string();
    let is_default = !default_name.is_empty() && name == default_name;
    let default_vol = is_default
        .then(|| extract_node_props_volume(info))
        .and_then(|(vol, muted, has_vol)| has_vol.then_some((vol, muted)));
    (
        AudioDevice {
            id,
            name,
            description,
            is_default,
        },
        default_vol,
    )
}

fn parse_stream_node(id: u32, info: &PwNodeInfo, props: &PwNodeProps) -> (AudioStream, bool) {
    let app_name = trimmed_non_empty(props.application_name.as_deref())
        .or_else(|| trimmed_non_empty(props.node_description.as_deref()))
        .or_else(|| trimmed_non_empty(props.node_name.as_deref()))
        .map(str::to_string)
        .unwrap_or_else(|| format!("App #{id}"));
    let media_name = clean_media_name(&app_name, trimmed_non_empty(props.media_name.as_deref()));
    let (volume, muted, has_vol) = extract_node_props_volume(info);
    let running = info.state.eq_ignore_ascii_case("running");
    (
        AudioStream {
            id,
            app_name,
            media_name,
            volume,
            muted,
            running,
        },
        has_vol,
    )
}

fn insert_node(graph: &mut PwGraph, item: &PwObject, default_sink: &str, default_source: &str) {
    if item.obj_type != "PipeWire:Interface:Node" {
        return;
    }
    let (Some(id), Some(info)) = (item.id, item.info.as_ref()) else {
        return;
    };
    let Some(props) = info.props.as_ref() else {
        return;
    };
    match props.media_class.as_deref() {
        Some("Audio/Sink") => {
            let (dev, vol) = parse_device_node(id, info, props, default_sink, "Output Device");
            if let Some(v) = vol {
                graph.default_sink_vol = Some(v);
            }
            graph.sinks.push(dev);
        }
        Some("Audio/Source") => {
            let (dev, vol) = parse_device_node(id, info, props, default_source, "Input Device");
            if let Some(v) = vol {
                graph.default_source_vol = Some(v);
            }
            graph.sources.push(dev);
        }
        Some("Stream/Output/Audio") => graph.streams.push(parse_stream_node(id, info, props)),
        _ => {}
    }
}

fn sort_graph(graph: &mut PwGraph) {
    let cmp_dev = |a: &AudioDevice, b: &AudioDevice| {
        a.description
            .to_ascii_lowercase()
            .cmp(&b.description.to_ascii_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    };
    graph.sinks.sort_by(cmp_dev);
    graph.sources.sort_by(cmp_dev);
    graph.streams.sort_by(|(a, _), (b, _)| {
        b.running
            .cmp(&a.running)
            .then_with(|| {
                a.app_name
                    .to_ascii_lowercase()
                    .cmp(&b.app_name.to_ascii_lowercase())
            })
            .then_with(|| a.id.cmp(&b.id))
    });
}

pub(super) fn parse_pw_dump(raw: &str) -> Option<PwGraph> {
    let items: Vec<PwObject> = serde_json::from_str(raw).ok()?;
    let (default_sink, default_source) = extract_default_routes(&items);
    let mut graph = PwGraph::default();
    for item in &items {
        insert_node(&mut graph, item, &default_sink, &default_source);
    }
    sort_graph(&mut graph);
    Some(graph)
}
