use super::monitors::{parse_awww_query_outputs, parse_hyprland_monitors_json};
use super::*;
use crate::{EntryAction, Extension};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_test_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "daleph-wp-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn resolves_default_tilde_and_absolute_dirs() {
    let def = resolve_wallpaper_dir("");
    assert!(def.ends_with("Pictures/Wallpapers"));

    let tilde = resolve_wallpaper_dir("~/my-walls");
    assert!(tilde.ends_with("my-walls"));
    assert!(!tilde.to_string_lossy().contains('~'));

    assert_eq!(
        resolve_wallpaper_dir("/tmp/walls"),
        PathBuf::from("/tmp/walls")
    );
}

#[test]
fn validates_supported_wallpaper_extensions_case_insensitively() {
    for valid in ["a.jpg", "b.JPEG", "c.png", "d.WeBp", "e.gif"] {
        assert!(is_supported_wallpaper(Path::new(valid)));
    }
    for invalid in ["notes.txt", "icon.svg", "clip.mp4", "noext"] {
        assert!(!is_supported_wallpaper(Path::new(invalid)));
    }
}

#[test]
fn scan_follows_symlinks_and_stays_at_depth_one() {
    let root = temp_test_dir("scan");
    let external = temp_test_dir("ext");
    let nested = root.join("nested");
    fs::create_dir_all(&nested).expect("nested");

    fs::write(root.join("alpha.png"), b"png").expect("alpha");
    fs::write(root.join("readme.txt"), b"txt").expect("txt");
    fs::write(nested.join("deep.jpg"), b"deep").expect("deep");

    let target = external.join("linked.webp");
    fs::write(&target, b"webp").expect("target");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, root.join("beta.webp")).expect("symlink");

    let items = scan_wallpapers(&root);
    let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, vec!["alpha", "beta"]);
    assert_eq!(items[0].ext_badge, "PNG");
    assert_eq!(items[1].ext_badge, "WEBP");

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&external);
}

#[test]
fn pick_random_per_monitor_is_distinct_when_enough_images_and_wraps() {
    let monitors = vec!["DP-1".into(), "DP-2".into(), "HDMI-A-1".into()];
    let make_item = |name: &str| WallpaperItem {
        name: name.into(),
        path: PathBuf::from(format!("/tmp/{name}.png")),
        ext_badge: "PNG".into(),
        thumb_key: format!("wp:{name}"),
    };

    let five = ["a", "b", "c", "d", "e"].map(make_item);
    let assigned = pick_random_per_monitor(&monitors, &five, 42);
    assert_eq!(assigned.len(), 3);
    let unique: HashSet<PathBuf> = assigned.iter().map(|(_, p)| p.clone()).collect();
    assert_eq!(unique.len(), 3);

    let two = ["only1", "only2"].map(make_item);
    let wrapped = pick_random_per_monitor(&monitors, &two, 99);
    assert_eq!(wrapped.len(), 3);
    let wrapped_unique: HashSet<PathBuf> = wrapped.iter().map(|(_, p)| p.clone()).collect();
    assert_eq!(wrapped_unique.len(), 2);
}

#[test]
fn parses_hyprland_monitors_and_awww_query_outputs() {
    let json = r#"[{"name":"DP-1"},{"name":"HDMI-A-1"},{"name":"DP-1"}]"#;
    assert_eq!(parse_hyprland_monitors_json(json), vec!["DP-1", "HDMI-A-1"]);

    let query = ": DP-1: 2560x1440, scale: 1, currently displaying: image: /tmp/a.png\nHDMI-A-1: 1920x1080\nwarning: ignored\n";
    assert_eq!(parse_awww_query_outputs(query), vec!["DP-1", "HDMI-A-1"]);
}

fn sample_wallpaper_ext() -> WallpaperExtension {
    let items = vec![
        WallpaperItem {
            name: "sunset".into(),
            path: PathBuf::from("/tmp/sunset.jpg"),
            ext_badge: "JPG".into(),
            thumb_key: "wp:/tmp/sunset.jpg".into(),
        },
        WallpaperItem {
            name: "forest".into(),
            path: PathBuf::from("/tmp/forest.png"),
            ext_badge: "PNG".into(),
            thumb_key: "wp:/tmp/forest.png".into(),
        },
    ];
    WallpaperExtension::new(
        "wp".into(),
        PathBuf::from("/tmp"),
        items,
        vec!["DP-1".into(), "HDMI-A-1".into()],
    )
}

#[test]
fn extension_queries_and_filters_wallpapers() {
    let ext = sample_wallpaper_ext();
    assert!(ext.query("sunset", false).is_empty());
    let all = ext.query("", true);
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].action, EntryAction::SetRandomWallpapersPerMonitor);
}

#[test]
fn extension_cycles_target_monitor_into_wallpaper_actions() {
    let mut ext = sample_wallpaper_ext();
    assert_eq!(ext.target(), &WallpaperTarget::AllMonitors);
    ext.cycle_target();
    assert_eq!(ext.target(), &WallpaperTarget::Monitor("DP-1".into()));

    let dp1 = ext.query("sun", true);
    assert!(dp1.iter().any(|e| {
        e.action
            == EntryAction::SetWallpaper {
                path: PathBuf::from("/tmp/sunset.jpg"),
                monitor: Some("DP-1".into()),
            }
    }));

    ext.cycle_target();
    assert_eq!(ext.target(), &WallpaperTarget::Monitor("HDMI-A-1".into()));
    ext.cycle_target();
    assert_eq!(ext.target(), &WallpaperTarget::AllMonitors);
}
