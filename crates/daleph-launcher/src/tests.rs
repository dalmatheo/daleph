use super::*;

fn test_engine() -> LauncherEngine {
    LauncherEngine {
        config: LauncherConfig::default(),
        apps: AppsExtension::new(Vec::new(), Default::default()),
        calc: Some(CalcExtension::new("=".into())),
        clipboard: Some(ClipboardExtension::new(
            "cb".into(),
            vec![ClipItem {
                raw_line: "1\tsecret token".into(),
                id: "1".into(),
                preview: "secret token".into(),
                is_binary: false,
                is_image: false,
            }],
        )),
        web: Some(WebSearchExtension::new("w".into(), web::default_engines())),
        wallpapers: Some(WallpaperExtension::new(
            "wp".into(),
            std::path::PathBuf::from("/tmp"),
            vec![WallpaperItem {
                name: "mountain".into(),
                path: std::path::PathBuf::from("/tmp/mountain.png"),
                ext_badge: "PNG".into(),
                thumb_key: "wp:/tmp/mountain.png".into(),
            }],
            vec!["DP-1".into(), "HDMI-A-1".into()],
        )),
        custom: Vec::new(),
    }
}

#[test]
fn engine_routes_inline_calc_clipboard_and_wallpaper_prefix() {
    let engine = test_engine();

    let math = engine.query(LauncherMode::All, "6 * 7");
    assert_eq!(math.len(), 1);
    assert_eq!(math[0].title, "42");
    assert_eq!(math[0].badge.as_deref(), Some("Calc"));

    let clip = engine.query(LauncherMode::All, "cb secret");
    assert_eq!(clip.len(), 1);
    assert_eq!(clip[0].title, "secret token");
    assert_eq!(clip[0].badge.as_deref(), Some("Clip"));

    let clip_mode = engine.query(LauncherMode::Clipboard, "");
    assert_eq!(clip_mode.len(), 1);

    let wp_prefix = engine.query(LauncherMode::All, "wp mount");
    assert_eq!(wp_prefix.len(), 1);
    assert_eq!(wp_prefix[0].title, "mountain");

    let wp_mode = engine.query(LauncherMode::Wallpapers, "");
    assert_eq!(wp_mode.len(), 2);
}
