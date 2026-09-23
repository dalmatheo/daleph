use super::lookup::{is_supported_extension, resolve_in_dir};
use super::pixmap::{argb_to_rgba, downscale, pick_pixmap};
use std::path::Path;

#[test]
fn argb_becomes_rgba() {
    assert_eq!(
        argb_to_rgba(1, 1, &[0x80, 0x10, 0x20, 0x30]),
        Some(vec![0x10, 0x20, 0x30, 0x80])
    );
}

#[test]
fn short_or_empty_pixmaps_are_rejected() {
    assert_eq!(argb_to_rgba(2, 2, &[0; 8]), None);
    assert_eq!(argb_to_rgba(0, 2, &[]), None);
}

#[test]
fn small_images_are_left_alone() {
    let (w, h, px) = downscale(2, 2, vec![7; 16], 48);
    assert_eq!((w, h, px.len()), (2, 2, 16));
}

#[test]
fn downscale_averages_and_keeps_alpha() {
    let rgba: Vec<u8> = (0..16).flat_map(|_| [255, 0, 0, 255]).collect();
    let (w, h, px) = downscale(4, 4, rgba, 2);
    assert_eq!((w, h), (2, 2));
    for chunk in px.as_chunks::<4>().0 {
        assert_eq!(*chunk, [255, 0, 0, 255]);
    }
}

#[test]
fn transparent_pixels_do_not_darken() {
    let mut rgba = Vec::new();
    for _ in 0..2 {
        rgba.extend_from_slice(&[255, 255, 255, 255, 0, 0, 0, 0]);
    }
    let (w, h, px) = downscale(2, 2, rgba, 1);
    assert_eq!((w, h), (1, 1));
    assert_eq!(&px[..3], &[255, 255, 255]);
}

#[test]
fn prefers_the_closest_larger_pixmap() {
    assert_eq!(pick_pixmap(&[16, 64, 32]), Some(2));
    assert_eq!(pick_pixmap(&[16, 22, 64]), Some(2)); // 64 beats shrinking-up 22
    assert_eq!(pick_pixmap(&[]), None);
    assert_eq!(pick_pixmap(&[0, -1]), None);
}

#[test]
fn rejects_unsupported_image_extensions() {
    assert!(is_supported_extension(Path::new("/tmp/icon.png")));
    assert!(is_supported_extension(Path::new("/tmp/icon.SVG")));
    assert!(!is_supported_extension(Path::new("/tmp/icon.xpm")));
    assert!(!is_supported_extension(Path::new("/tmp/icon")));
}

#[test]
fn resolves_nested_theme_path_icons() {
    let dir = std::env::temp_dir().join(format!("daleph-tray-icon-test-{}", std::process::id()));
    let nested = dir.join("hicolor/22x22/apps");
    std::fs::create_dir_all(&nested).unwrap();
    let icon_file = nested.join("my-app.png");
    std::fs::write(&icon_file, b"png").unwrap();
    std::fs::write(dir.join("bad-app.xpm"), b"xpm").unwrap();

    assert_eq!(resolve_in_dir(&dir, "my-app"), Some(icon_file));
    assert_eq!(resolve_in_dir(&dir, "bad-app"), None);

    std::fs::remove_dir_all(&dir).ok();
}
