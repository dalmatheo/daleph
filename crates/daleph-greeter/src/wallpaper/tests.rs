use super::json::update_background_in_jsonc;
use super::{apply_wallpaper, clear_wallpaper};
use crate::config::GreeterConfig;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "daleph-wallpaper-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn updates_background_in_jsonc_preserving_comments() {
    let sample = "// header comment\n{\n  // bg note\n  \"background\": null, // inline\n  \"clock_24h\": false\n}\n";
    let updated = update_background_in_jsonc(sample, Some("/etc/daleph/background.png")).unwrap();
    assert!(updated.contains("// header comment"));
    assert!(updated.contains("// bg note"));
    assert!(updated.contains("\"background\": \"/etc/daleph/background.png\", // inline"));
    let cfg: GreeterConfig = json5::from_str(&updated).unwrap();
    assert_eq!(
        cfg.background.as_deref(),
        Some("/etc/daleph/background.png")
    );
    assert!(!cfg.clock_24h);

    let cleared = update_background_in_jsonc(&updated, None).unwrap();
    assert!(cleared.contains("\"background\": null, // inline"));

    let empty = update_background_in_jsonc("{}", Some("/tmp/my wall \"1\".jpg")).unwrap();
    let empty_cfg: GreeterConfig = json5::from_str(&empty).unwrap();
    assert_eq!(
        empty_cfg.background.as_deref(),
        Some("/tmp/my wall \"1\".jpg")
    );

    let no_key = update_background_in_jsonc("{\"clock_24h\": false}", Some("/a.png")).unwrap();
    let no_key_cfg: GreeterConfig = json5::from_str(&no_key).unwrap();
    assert_eq!(no_key_cfg.background.as_deref(), Some("/a.png"));
    assert!(!no_key_cfg.clock_24h);
}

#[test]
fn copies_replaces_and_clears_single_wallpaper() {
    let dir = temp_dir("single");
    let src_dir = dir.join("src");
    let dest_dir = dir.join("etc");
    fs::create_dir_all(&src_dir).unwrap();
    let cfg_path = dest_dir.join("greeter.jsonc");
    let png = src_dir.join("one.png");
    let jpg = src_dir.join("two.jpg");
    fs::write(&png, b"png").unwrap();
    fs::write(&jpg, b"jpg").unwrap();

    let res = apply_wallpaper(&png, &cfg_path, &dest_dir, true).unwrap();
    assert_eq!(res.configured_path, Some(dest_dir.join("background.png")));
    assert_eq!(res.copied_count, 1);
    assert!(dest_dir.join("background.png").is_file());

    let self_res =
        apply_wallpaper(&dest_dir.join("background.png"), &cfg_path, &dest_dir, true).unwrap();
    assert!(self_res.configured_path.unwrap().is_file());

    let res2 = apply_wallpaper(&jpg, &cfg_path, &dest_dir, true).unwrap();
    assert_eq!(res2.configured_path, Some(dest_dir.join("background.jpg")));
    assert!(!dest_dir.join("background.png").exists());
    assert!(dest_dir.join("background.jpg").is_file());

    let cleared = clear_wallpaper(&cfg_path, &dest_dir).unwrap();
    assert_eq!(cleared.configured_path, None);
    assert!(!dest_dir.join("background.jpg").exists());
    let cfg = GreeterConfig::load_from(&cfg_path);
    assert_eq!(cfg.background, None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn copies_directory_and_removes_stale_images() {
    let dir = temp_dir("dir");
    let src1 = dir.join("s1");
    let src2 = dir.join("s2");
    let dest_dir = dir.join("etc");
    fs::create_dir_all(&src1).unwrap();
    fs::create_dir_all(&src2).unwrap();
    fs::write(src1.join("a.png"), b"a").unwrap();
    fs::write(src1.join("b.webp"), b"b").unwrap();
    fs::write(src1.join("readme.txt"), b"x").unwrap();
    fs::write(src2.join("c.jpg"), b"c").unwrap();
    let cfg_path = dest_dir.join("greeter.jsonc");

    let r1 = apply_wallpaper(&src1, &cfg_path, &dest_dir, true).unwrap();
    assert_eq!(r1.copied_count, 2);
    assert!(dest_dir.join("backgrounds/a.png").is_file());
    assert!(dest_dir.join("backgrounds/b.webp").is_file());
    assert!(!dest_dir.join("backgrounds/readme.txt").exists());

    let r2 = apply_wallpaper(&src2, &cfg_path, &dest_dir, true).unwrap();
    assert_eq!(r2.copied_count, 1);
    assert!(!dest_dir.join("backgrounds/a.png").exists());
    assert!(dest_dir.join("backgrounds/c.jpg").is_file());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn supports_no_copy_and_rejects_invalid_inputs() {
    let dir = temp_dir("nocopy");
    let empty_dir = dir.join("empty");
    let dest_dir = dir.join("etc");
    fs::create_dir_all(&empty_dir).unwrap();
    let txt = dir.join("notes.txt");
    let img = dir.join("pic.png");
    fs::write(&txt, b"notes").unwrap();
    fs::write(&img, b"png").unwrap();
    let cfg_path = dest_dir.join("greeter.jsonc");

    assert!(apply_wallpaper(&dir.join("missing.png"), &cfg_path, &dest_dir, true).is_err());
    assert!(apply_wallpaper(&txt, &cfg_path, &dest_dir, true).is_err());
    assert!(apply_wallpaper(&empty_dir, &cfg_path, &dest_dir, true).is_err());

    let res = apply_wallpaper(&img, &cfg_path, &dest_dir, false).unwrap();
    assert_eq!(res.copied_count, 0);
    assert_eq!(
        res.configured_path.as_deref(),
        Some(fs::canonicalize(&img).unwrap().as_path())
    );
    assert!(!dest_dir.join("background.png").exists());
    let _ = fs::remove_dir_all(&dir);
}
