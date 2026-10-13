use super::pw_dump::parse_pw_dump;
use super::wpctl::parse_wpctl_volume;

#[test]
fn parses_wpctl_volume_and_mute() {
    assert_eq!(parse_wpctl_volume("Volume: 0.65"), Some((0.65, false)));
    assert_eq!(
        parse_wpctl_volume("Volume: 0.00 [MUTED]\n"),
        Some((0.0, true))
    );
    assert_eq!(parse_wpctl_volume("invalid"), None);
}

#[test]
fn parses_pw_dump_sinks_sources_and_app_streams() {
    let raw = r#"[
        {
            "id": 35,
            "type": "PipeWire:Interface:Metadata",
            "props": { "metadata.name": "default" },
            "metadata": [
                {
                    "subject": 0,
                    "key": "default.audio.sink",
                    "value": { "name": "bluez_output.AA_BB.1" }
                },
                {
                    "subject": 0,
                    "key": "default.audio.source",
                    "value": "{\"name\":\"alsa_input.mic\"}"
                }
            ]
        },
        {
            "id": 42,
            "type": "PipeWire:Interface:Node",
            "info": {
                "state": "suspended",
                "props": {
                    "media.class": "Audio/Sink",
                    "node.name": "alsa_output.analog",
                    "node.description": "Built-in Audio"
                },
                "params": { "Props": [{ "channelVolumes": [0.512, 0.512], "mute": false }] }
            }
        },
        {
            "id": 43,
            "type": "PipeWire:Interface:Node",
            "info": {
                "state": "running",
                "props": {
                    "media.class": "Audio/Sink",
                    "node.name": "bluez_output.AA_BB.1",
                    "node.description": "WH-1000XM5"
                },
                "params": { "Props": [{ "channelVolumes": [0.125, 0.125], "mute": false }] }
            }
        },
        {
            "id": 44,
            "type": "PipeWire:Interface:Node",
            "info": {
                "state": "idle",
                "props": {
                    "media.class": "Audio/Source",
                    "node.name": "alsa_input.mic",
                    "node.description": "Internal Microphone"
                }
            }
        },
        {
            "id": 88,
            "type": "PipeWire:Interface:Node",
            "info": {
                "state": "running",
                "props": {
                    "media.class": "Stream/Output/Audio",
                    "application.name": "Firefox",
                    "media.name": "Lo-Fi Radio — YouTube"
                },
                "params": { "Props": [{ "channelVolumes": [0.512, 0.512], "mute": false }] }
            }
        },
        {
            "id": 89,
            "type": "PipeWire:Interface:Node",
            "info": {
                "state": "idle",
                "props": {
                    "media.class": "Stream/Output/Audio",
                    "application.name": "Spotify",
                    "media.name": "Spotify"
                },
                "params": { "Props": [{ "channelVolumes": [0.125, 0.125], "mute": true }] }
            }
        }
    ]"#;

    let graph = parse_pw_dump(raw).expect("valid pw-dump json");
    assert_eq!(graph.sinks.len(), 2);
    assert_eq!(graph.sinks[0].description, "Built-in Audio");
    assert!(!graph.sinks[0].is_default);
    assert_eq!(graph.sinks[1].id, 43);
    assert!(graph.sinks[1].is_default);

    assert_eq!(graph.sources.len(), 1);
    assert_eq!(graph.sources[0].id, 44);
    assert!(graph.sources[0].is_default);

    let (sv, sm) = graph.default_sink_vol.unwrap();
    assert!((sv - 0.5).abs() < 0.001 && !sm);

    assert_eq!(graph.streams.len(), 2);
    let (ff, ff_has_vol) = &graph.streams[0];
    assert!(ff_has_vol);
    assert_eq!(ff.id, 88);
    assert_eq!(ff.app_name, "Firefox");
    assert_eq!(ff.media_name.as_deref(), Some("Lo-Fi Radio — YouTube"));
    assert!((ff.volume - 0.8).abs() < 0.001);
    assert!(!ff.muted);
    assert!(ff.running);

    let (sp, sp_has_vol) = &graph.streams[1];
    assert!(sp_has_vol);
    assert_eq!(sp.app_name, "Spotify");
    assert_eq!(sp.media_name, None); // suppressed when identical to app_name
    assert!((sp.volume - 0.5).abs() < 0.001);
    assert!(sp.muted);
    assert!(!sp.running);
}
