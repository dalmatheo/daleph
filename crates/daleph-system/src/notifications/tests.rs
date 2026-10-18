use std::collections::HashMap;
use std::sync::Weak;
use zbus::zvariant::{OwnedValue, Value};

use super::dbus::{DalephControlIface, FdoNotificationsIface};
use super::image_data::{downscale_rgba, parse_image_data};
use super::media::{resolve_media, MediaInput};
use super::media_kind::normalize_remote_media_url;
use super::parse::{compute_expire_ms, parse_actions, parse_body_and_image, parse_urgency};
use super::types::{NotificationItem, NotificationMedia, NotificationUrgency, NotificationsStatus};
use super::unfurl::{extract_html_media_url, sniff_media_kind, MediaKind};

#[test]
fn parses_actions_urgency_and_configurable_timeout() {
    let actions = parse_actions(&[
        "default".into(),
        "".into(),
        "reply".into(),
        "Reply".into(),
        "dangling".into(),
    ]);
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].key, "default");
    assert_eq!(actions[0].label, "Open");
    assert_eq!(actions[1].key, "reply");
    assert_eq!(actions[1].label, "Reply");

    let mut hints = HashMap::new();
    hints.insert("urgency".into(), OwnedValue::from(2u8));
    assert_eq!(parse_urgency(&hints), NotificationUrgency::Critical);
    assert_eq!(
        compute_expire_ms(NotificationUrgency::Critical, -1, 5_000),
        0
    );
    assert_eq!(
        compute_expire_ms(NotificationUrgency::Normal, -1, 8_500),
        8_500
    );
    assert_eq!(compute_expire_ms(NotificationUrgency::Normal, -1, 0), 0);
    assert_eq!(compute_expire_ms(NotificationUrgency::Low, 200, 5_000), 500);
}

#[test]
fn extracts_inline_body_image_and_cleans_markup() {
    let tmp = std::env::temp_dir().join("daleph_notif_test_img.png");
    let _ = std::fs::write(&tmp, b"fake");
    let uri = format!("file://{}", tmp.display());
    let raw =
        format!("<b>Alice</b> sent &amp; shared:<br><img src=\"{uri}\" alt=\"pic\"/>Check this!");
    let (clean, img, remote) = parse_body_and_image(&raw);
    let _ = std::fs::remove_file(&tmp);

    assert_eq!(clean, "Alice sent & shared:\nCheck this!");
    assert_eq!(img.as_deref(), Some(tmp.to_string_lossy().as_ref()));
    assert!(remote.is_none());
}

#[test]
fn extracts_klipy_discord_and_teams_urls_and_opengraph_gifs() {
    let (clean, local, remote) =
        parse_body_and_image("Look at this https://klipy.com/gifs/dancing-cat-123!");
    assert_eq!(
        clean,
        "Look at this https://klipy.com/gifs/dancing-cat-123!"
    );
    assert!(local.is_none());
    assert_eq!(
        remote,
        Some(("https://klipy.com/gifs/dancing-cat-123".to_string(), false))
    );

    let (_, _, img_tag_remote) = parse_body_and_image(
        r#"Sent a GIF <img src="https://media.tenor.com/abc/cat.gif?c=1&amp;d=2"/>"#,
    );
    assert_eq!(
        img_tag_remote,
        Some((
            "https://media.tenor.com/abc/cat.gif?c=1&d=2".to_string(),
            true
        ))
    );

    let klipy_html = r#"<!doctype html><html><head>
        <meta content="https://static.klipy.com/ii/thumb.jpg" property="og:image"/>
        <meta content="https://static.klipy.com/ii/anim.gif?w=320&amp;h=180" property="og:image"/>
    </head></html>"#;
    assert_eq!(
        extract_html_media_url(klipy_html, "https://klipy.com/gifs/dancing-cat", false).as_deref(),
        Some("https://static.klipy.com/ii/anim.gif?w=320&h=180")
    );

    let docs_html = r#"<html><head><meta property="og:image" content="https://example.org/logo.png"/></head></html>"#;
    assert!(extract_html_media_url(docs_html, "https://example.org/docs", false).is_none());

    assert_eq!(sniff_media_kind(b"GIF89a......"), MediaKind::Gif);
    assert_eq!(
        sniff_media_kind(b"RIFF\x00\x00\x00\x00WEBP"),
        MediaKind::WebP
    );

    let tenor_html = r#"<!doctype html><html><head>
        <link rel="canonical" href="https://tenor.com/b1234.gif"/>
        <meta property="og:image" content="https://media.tenor.com/abc/thumb.png"/>
    </head><body>"https://media1.tenor.com/m/abc/cat.gif?c=1&amp;d=2"</body></html>"#;
    assert_eq!(
        extract_html_media_url(tenor_html, "https://tenor.com/view/cat-1234", false).as_deref(),
        Some("https://media1.tenor.com/m/abc/cat.gif?c=1&d=2")
    );
}

#[test]
fn preserves_remote_link_when_avatar_hint_is_present_and_normalizes_urls() {
    let tmp = std::env::temp_dir().join("daleph_notif_avatar_test.png");
    let _ = std::fs::write(&tmp, b"avatar");
    let mut hints = HashMap::new();
    hints.insert(
        "image-path".into(),
        OwnedValue::try_from(Value::from(tmp.to_string_lossy().into_owned())).unwrap(),
    );
    let (_, local_img, remote_url) =
        parse_body_and_image("Check https://example.com and <https://tenor.com/view/cat-gif-99>");
    let resolved = resolve_media(MediaInput {
        id: 7,
        app_name: "Discord",
        raw_app_icon: "",
        hints: &hints,
        inline_local_img: local_img,
        inline_remote_url: remote_url,
    });
    let _ = std::fs::remove_file(&tmp);

    assert_eq!(
        resolved.remote_body_url,
        Some(("https://tenor.com/view/cat-gif-99".into(), false))
    );
    assert!(matches!(
        resolved.avatar_or_icon,
        Some(NotificationMedia::File(_))
    ));
    assert!(resolved.body_image.is_none());

    assert_eq!(
        normalize_remote_media_url("https://cdn.discordapp.com/attachments/1/2/a.gif?ex=1"),
        "https://media.discordapp.net/attachments/1/2/a.gif?ex=1&width=280&height=150&animated=true"
    );
    assert_eq!(
        normalize_remote_media_url("https://media1.tenor.com/m/abcAAAAC/cat.gif"),
        "https://media1.tenor.com/m/abcAAAAM/cat.gif"
    );
    assert_eq!(
        normalize_remote_media_url("https://media.giphy.com/media/xyz/giphy.gif"),
        "https://media.giphy.com/media/xyz/200w.gif"
    );
    assert_eq!(
        normalize_remote_media_url("https://i.imgur.com/xyz.gifv"),
        "https://i.imgur.com/xyz.mp4"
    );
    assert_eq!(
        normalize_remote_media_url("https://x.com/user/status/123"),
        "https://fxtwitter.com/user/status/123"
    );
}

#[test]
fn downscales_rgb_and_rgba_image_data() {
    let (w, h, rgba) = downscale_rgba(8, 4, vec![255u8; 8 * 4 * 4], 4, 4);
    assert_eq!((w, h), (4, 2));
    assert_eq!(rgba.len(), 4 * 2 * 4);
    assert_eq!(&rgba[..4], &[255, 255, 255, 255]);

    let raw_rgb = vec![10u8, 20, 30, 40, 50, 60];
    let val =
        OwnedValue::try_from(Value::from((2i32, 1i32, 6i32, false, 8i32, 3i32, raw_rgb))).unwrap();
    let (pw, ph, parsed) = parse_image_data(&val).unwrap();
    assert_eq!((pw, ph), (2, 1));
    assert_eq!(parsed, vec![10, 20, 30, 255, 40, 50, 60, 255]);
}

#[test]
fn dnd_suppresses_visible_toasts_without_losing_unread_count() {
    let item = NotificationItem {
        id: 1,
        app_name: "Discord".into(),
        summary: "Alex".into(),
        body: "Ping".into(),
        urgency: NotificationUrgency::Normal,
        actions: Vec::new(),
        app_icon: Some(NotificationMedia::IconName("discord".into())),
        icon: Some(NotificationMedia::IconName("discord".into())),
        body_image: None,
        timestamp_secs: 100,
        expire_ms: 5000,
        toast_visible: true,
        read: false,
    };
    let mut status = NotificationsStatus {
        available: true,
        is_primary_host: true,
        dnd: false,
        unread_count: 1,
        items: vec![item],
    };
    assert_eq!(status.visible_toasts().len(), 1);
    assert_eq!(status.unread_count(), 1);

    status.dnd = true;
    assert!(status.visible_toasts().is_empty());
    assert_eq!(status.unread_count(), 1);
}

#[test]
fn dbus_interfaces_hold_weak_state_preventing_connection_cycles() {
    let fdo = FdoNotificationsIface { state: Weak::new() };
    let ctrl = DalephControlIface { state: Weak::new() };
    assert!(fdo.state.upgrade().is_none());
    assert!(ctrl.state.upgrade().is_none());
    assert_eq!(ctrl.get_state(), "");
}
