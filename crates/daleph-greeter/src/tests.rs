use crate::background::{paths_from_target, BackgroundPlan};
use crate::config::GreeterConfig;
use crate::ipc::{decode_response, encode_request, AuthMessageType, ErrorType, Request, Response};
use crate::keyboard::{
    build_layout_list, keymap_to_xkb, parse_localectl_status, parse_vconsole_conf, parse_xorg_conf,
    KeyboardLayout,
};
use crate::leds::{parse_hyprland_locks, parse_led_brightness, read_sysfs_locks, LockIndicators};
use crate::pam::{is_fingerprint_prompt, pam_config_has_fprintd};
use crate::secret::{zeroize_string, SecretString};
use crate::sessions::{
    build_session_env, parse_session_desktop, shell_split_exec, GreeterState, SessionType,
};
use crate::users::parse_passwd;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "daleph-greeter-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn greetd_ipc_roundtrips_wire_frames() {
    let frame = encode_request(&Request::CreateSession {
        username: "dalmatheo".into(),
    })
    .expect("encode");
    let len = u32::from_ne_bytes(frame[..4].try_into().expect("4 bytes")) as usize;
    assert_eq!(len, frame.len() - 4);
    assert!(std::str::from_utf8(&frame[4..])
        .expect("utf8")
        .contains("\"create_session\""));

    let auth = decode_response(
        br#"{"type":"auth_message","auth_message_type":"secret","auth_message":"Password:"}"#,
    )
    .expect("decode");
    assert_eq!(
        auth,
        Response::AuthMessage {
            auth_message_type: AuthMessageType::Secret,
            auth_message: "Password:".into(),
        }
    );

    let err = decode_response(
        br#"{"type":"error","error_type":"auth_error","description":"bad password"}"#,
    )
    .expect("decode");
    assert_eq!(
        err,
        Response::Error {
            error_type: ErrorType::AuthError,
            description: "bad password".into(),
        }
    );
}

#[test]
fn detects_vconsole_xorg_localectl_and_builds_layout_list() {
    assert_eq!(
        parse_vconsole_conf("KEYMAP=fr\nXKBLAYOUT=fr\n"),
        Some(KeyboardLayout::new("fr", ""))
    );
    assert_eq!(
        parse_vconsole_conf("KEYMAP=fr-bepo\n"),
        Some(KeyboardLayout::new("fr", "bepo"))
    );
    assert_eq!(keymap_to_xkb("uk"), Some(KeyboardLayout::new("gb", "")));
    assert_eq!(
        parse_xorg_conf("Option \"XkbLayout\" \"de,us\"\nOption \"XkbVariant\" \"nodeadkeys,\""),
        Some(KeyboardLayout::new("de", "nodeadkeys"))
    );
    assert_eq!(
        parse_localectl_status(
            "   System Locale: LANG=fr_FR.UTF-8\n       VC Keymap: fr\n      X11 Layout: fr"
        ),
        Some(KeyboardLayout::new("fr", ""))
    );

    let auto = build_layout_list(&[], KeyboardLayout::new("fr", ""));
    assert_eq!(auto.len(), 2);
    assert_eq!(auto[0].layout, "fr");
    assert_eq!(auto[1].layout, "us");

    let explicit = build_layout_list(
        &["us(intl)".into(), "fr:bepo".into()],
        KeyboardLayout::new("fr", ""),
    );
    assert_eq!(explicit.len(), 2);
    assert_eq!(explicit[0], KeyboardLayout::new("us", "intl"));
    assert_eq!(explicit[1], KeyboardLayout::new("fr", "bepo"));
}

#[test]
fn parses_sessions_env_shell_tokens_and_state() {
    let desktop = "[Desktop Entry]\nName=Hyprland\nExec=start-hyprland \"--my flag\"\nDesktopNames=Hyprland\n";
    let session =
        parse_session_desktop("hyprland", desktop, SessionType::Wayland).expect("session");
    assert_eq!(session.name, "Hyprland");
    assert_eq!(
        shell_split_exec(&session.exec),
        vec!["start-hyprland", "--my flag"]
    );
    let mut extra = HashMap::new();
    extra.insert("MOZ_ENABLE_WAYLAND".into(), "1".into());
    let env = build_session_env(&session, &extra);
    assert!(env.contains(&"XDG_SESSION_TYPE=wayland".to_string()));
    assert!(env.contains(&"XDG_CURRENT_DESKTOP=Hyprland".to_string()));
    assert!(env.contains(&"MOZ_ENABLE_WAYLAND=1".to_string()));

    let hidden = "[Desktop Entry]\nName=Hidden\nExec=foo\nNoDisplay=true\n";
    assert!(parse_session_desktop("hidden", hidden, SessionType::Wayland).is_none());

    let dir = temp_dir("state");
    let state_path = dir.join("state.json");
    let mut st = GreeterState::default();
    st.record_login("alice", "Hyprland");
    st.record_login("bob", "Sway");
    st.save(&state_path);
    let loaded = GreeterState::load(&state_path);
    assert_eq!(loaded, st);
    assert_eq!(loaded.session_for_user("alice"), Some("Hyprland"));
    assert_eq!(loaded.session_for_user("bob"), Some("Sway"));
    assert_eq!(loaded.session_for_user("carol"), Some("Sway"));

    let legacy: GreeterState =
        serde_json::from_str(r#"{"last_user":"alice","last_session":"Hyprland"}"#).expect("legacy");
    assert_eq!(legacy.session_for_user("alice"), Some("Hyprland"));
    assert!(legacy.user_sessions.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn zeroizes_secret_strings_and_redacts_debug() {
    let mut raw = String::from("hunter2");
    zeroize_string(&mut raw);
    assert!(raw.is_empty());

    let mut secret = SecretString::new("topsecret".into());
    assert_eq!(format!("{secret:?}"), "[REDACTED]");
    assert_eq!(secret.as_str(), "topsecret");
    secret.replace("nextpass".into());
    let taken = secret.take();
    assert!(secret.is_empty() && taken.as_str() == "nextpass");
}

#[test]
fn filters_human_users_and_scans_backgrounds() {
    let passwd = "\
root:x:0:0:root:/root:/bin/bash
greeter:x:962:962:Greeter:/var/lib/greeter:/usr/bin/nologin
alice:x:1000:1000:Alice Cooper,Room 1:/home/alice:/bin/zsh
nobody:x:65534:65534:Kernel Overflow:/:/sbin/nologin
bob:x:1001:1001::/home/bob:/bin/bash
service:x:1002:1002:Svc:/:/usr/bin/nologin
";
    let users = parse_passwd(passwd);
    let names: Vec<&str> = users.iter().map(|u| u.username.as_str()).collect();
    assert_eq!(names, vec!["alice", "bob"]);
    assert_eq!(users[0].display_name, "Alice Cooper");
    assert_eq!(users[1].display_name, "bob");

    let dir = temp_dir("bg");
    fs::write(dir.join("a.png"), b"png").expect("a");
    fs::write(dir.join("b.jpg"), b"jpg").expect("b");
    fs::write(dir.join("notes.txt"), b"txt").expect("txt");
    assert_eq!(paths_from_target(&dir).len(), 2);

    let mut plan = BackgroundPlan::discover(Some(&dir), None);
    assert!(plan.has_multiple());
    let first = plan.current_path().expect("first").clone();
    let second = plan.cycle_next().expect("second").clone();
    assert_ne!(first, second);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn loads_jsonc_greeter_config() {
    let dir = temp_dir("cfg");
    let path = dir.join("greeter.jsonc");
    fs::write(
        &path,
        "// comment\n{ background: '/tmp/wp.jpg', background_dim: 0.5, clock_24h: false }\n",
    )
    .expect("write");
    let cfg = GreeterConfig::load_from(&path);
    assert_eq!(cfg.background.as_deref(), Some("/tmp/wp.jpg"));
    assert!((cfg.background_dim - 0.5).abs() < 1e-6);
    assert!(!cfg.clock_24h);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn parses_lock_indicators_from_hyprland_and_sysfs() {
    let json = r#"{"keyboards":[
        {"main":false,"capsLock":false,"numLock":true},
        {"main":true,"capsLock":true,"numLock":false}
    ]}"#;
    assert_eq!(
        parse_hyprland_locks(json),
        Some(LockIndicators {
            caps_lock: true,
            num_lock: false
        })
    );
    assert!(parse_led_brightness("1\n"));
    assert!(!parse_led_brightness("0\n"));

    let dir = temp_dir("leds");
    let caps = dir.join("input2::capslock");
    let num = dir.join("input2::numlock");
    fs::create_dir_all(&caps).expect("caps dir");
    fs::create_dir_all(&num).expect("num dir");
    fs::write(caps.join("brightness"), "1\n").expect("caps");
    fs::write(num.join("brightness"), "0\n").expect("num");
    assert_eq!(
        read_sysfs_locks(&dir),
        LockIndicators {
            caps_lock: true,
            num_lock: false
        }
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn detects_pam_fprintd_and_fingerprint_prompts() {
    assert!(!pam_config_has_fprintd(
        "# auth sufficient pam_fprintd.so\nauth required pam_unix.so"
    ));
    assert!(pam_config_has_fprintd("auth sufficient pam_fprintd.so\n"));
    assert!(is_fingerprint_prompt(
        "Place your right index finger on the reader"
    ));
    assert!(!is_fingerprint_prompt("Password:"));
}
