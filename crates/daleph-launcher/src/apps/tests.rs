use super::cache::{read_apps_cache, write_apps_cache, DirStamp};
use super::desktop::{parse_desktop_file, DesktopApp};
use super::launch::parse_exec_args;
use std::fs;
use std::path::PathBuf;

fn sample_app() -> DesktopApp {
    DesktopApp {
        id: "kitty.desktop".into(),
        name: "Kitty".into(),
        generic_name: None,
        comment: None,
        exec: "kitty".into(),
        icon_name: "kitty".into(),
        terminal: false,
        working_dir: None,
        keywords: vec![],
    }
}

#[test]
fn strips_desktop_field_codes_and_respects_quotes() {
    assert_eq!(
        parse_exec_args(r#"/usr/bin/firefox --new-window "%u""#),
        vec!["/usr/bin/firefox", "--new-window"]
    );
    assert_eq!(
        parse_exec_args(r#"env "FOO=bar baz" code %F"#),
        vec!["env", "FOO=bar baz", "code"]
    );
}

#[test]
fn parses_desktop_entry_ignoring_hidden_and_nodisplay() {
    let raw = "\
[Desktop Entry]
Type=Application
Name=Kitty Terminal
GenericName=Terminal Emulator
Exec=kitty %u
Icon=utilities-terminal
Keywords=shell;prompt;command;
";
    let app = parse_desktop_file("kitty.desktop".into(), raw).unwrap();
    assert_eq!(app.name, "Kitty Terminal");
    assert_eq!(app.keywords, vec!["shell", "prompt", "command"]);

    let hidden = "[Desktop Entry]\nType=Application\nName=Secret\nExec=foo\nNoDisplay=true\n";
    assert!(parse_desktop_file("secret.desktop".into(), hidden).is_none());
}

#[test]
fn apps_disk_cache_hits_on_matching_stamps_and_invalidates_on_change() {
    let tmp_dir =
        std::env::temp_dir().join(format!("daleph-apps-cache-test-{}", std::process::id()));
    let _ = fs::create_dir_all(&tmp_dir);
    let cache_file = tmp_dir.join("apps-cache.json");

    let stamps = vec![DirStamp {
        path: PathBuf::from("/usr/share/applications"),
        secs: 1_700_000_000,
        nanos: 42,
    }];
    let sample = vec![sample_app()];

    write_apps_cache(&cache_file, stamps.clone(), &sample);
    assert_eq!(read_apps_cache(&cache_file, &stamps), Some(sample));

    let changed = vec![DirStamp {
        path: PathBuf::from("/usr/share/applications"),
        secs: 1_700_000_001,
        nanos: 0,
    }];
    assert_eq!(read_apps_cache(&cache_file, &changed), None);
    let _ = fs::remove_dir_all(&tmp_dir);
}
