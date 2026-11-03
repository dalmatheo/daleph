use super::palette::Palette;
use crate::Message;
use daleph_system::{NotificationItem, NotificationMedia};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{container, image, svg};
use iced::{Border, ContentFit, Element, Length};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub enum NotifMediaHandle {
    Raster(image::Handle),
    Vector(svg::Handle),
    Animated { frames: Vec<image::Handle> },
}

pub(super) fn load_notif_media(media: &NotificationMedia) -> Option<NotifMediaHandle> {
    match media {
        NotificationMedia::File(path) | NotificationMedia::TempFile(path) => {
            path_to_media_handle(Path::new(path))
        }
        NotificationMedia::AnimatedFrames { frames, .. } => load_animated_frames(frames),
        NotificationMedia::IconName(name) => {
            let resolved = resolve_app_icon_with_fallbacks(name)?;
            path_to_media_handle(&resolved)
        }
        NotificationMedia::RawRgbaFile {
            path,
            width,
            height,
        } => load_raw_rgba(path, *width, *height),
    }
}

fn load_animated_frames(frames: &[String]) -> Option<NotifMediaHandle> {
    let handles: Vec<image::Handle> = frames
        .iter()
        .filter(|p| Path::new(p).is_file())
        .map(image::Handle::from_path)
        .collect();
    match handles.len() {
        0 => None,
        1 => handles.into_iter().next().map(NotifMediaHandle::Raster),
        _ => Some(NotifMediaHandle::Animated { frames: handles }),
    }
}

fn load_raw_rgba(path: &str, width: u32, height: u32) -> Option<NotifMediaHandle> {
    if width == 0 || height == 0 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let expected = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if bytes.len() < expected {
        return None;
    }
    Some(NotifMediaHandle::Raster(image::Handle::from_rgba(
        width, height, bytes,
    )))
}

fn resolve_app_icon_with_fallbacks(name: &str) -> Option<PathBuf> {
    if let Some(p) = daleph_tray::resolve_icon_name(name) {
        return Some(p);
    }
    let lower = name.trim().to_ascii_lowercase();
    if lower != name {
        if let Some(p) = daleph_tray::resolve_icon_name(&lower) {
            return Some(p);
        }
    }
    let hyphen = lower.replace(' ', "-");
    if hyphen != lower {
        if let Some(p) = daleph_tray::resolve_icon_name(&hyphen) {
            return Some(p);
        }
    }
    resolve_multiword_fallback(&hyphen)
}

fn resolve_multiword_fallback(hyphen: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = hyphen.split('-').filter(|s| !s.is_empty()).collect();
    if parts.len() < 2 {
        return None;
    }
    let (&first, &last) = (parts.first()?, parts.last()?);
    for word in [first, last] {
        for candidate in [format!("{word}-for-linux"), word.to_string()] {
            if let Some(p) = daleph_tray::resolve_icon_name(&candidate) {
                return Some(p);
            }
        }
    }
    None
}

fn path_to_media_handle(path: &Path) -> Option<NotifMediaHandle> {
    if !path.is_file() {
        return None;
    }
    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    if is_svg {
        Some(NotifMediaHandle::Vector(svg::Handle::from_path(path)))
    } else {
        Some(NotifMediaHandle::Raster(image::Handle::from_path(path)))
    }
}

pub(super) fn render_media_icon<'a>(
    media: Option<&NotificationMedia>,
    cache: &HashMap<NotificationMedia, Option<NotifMediaHandle>>,
    anim_tick: u64,
    size: f32,
) -> Option<Element<'a, Message>> {
    let handle = cache.get(media?)?.as_ref()?;
    Some(match handle {
        NotifMediaHandle::Raster(h) => image(h.clone())
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .content_fit(ContentFit::Cover)
            .into(),
        NotifMediaHandle::Animated { frames } => {
            let frame = &frames[(anim_tick as usize) % frames.len()];
            image(frame.clone())
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .content_fit(ContentFit::Cover)
                .into()
        }
        NotifMediaHandle::Vector(h) => svg(h.clone())
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .into(),
    })
}

pub(super) fn notif_body_image<'a>(
    item: &NotificationItem,
    media_cache: &HashMap<NotificationMedia, Option<NotifMediaHandle>>,
    anim_tick: u64,
    p: &Palette,
) -> Option<Element<'a, Message>> {
    let handle = media_cache.get(item.body_image.as_ref()?)?.as_ref()?;
    let preview = media_preview_element(handle, anim_tick, p.px(128.0));
    let (bg, border, radius) = (p.surface, p.surface_border, p.px(7.0));
    Some(
        container(preview)
            .width(Length::Fill)
            .padding(3)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .style(move |_theme| container::Style {
                background: Some(bg.into()),
                border: Border {
                    color: border,
                    width: 1.0,
                    radius: radius.into(),
                },
                ..container::Style::default()
            })
            .into(),
    )
}

fn media_preview_element<'a>(
    handle: &NotifMediaHandle,
    anim_tick: u64,
    height: f32,
) -> Element<'a, Message> {
    match handle {
        NotifMediaHandle::Raster(h) => image(h.clone())
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .content_fit(ContentFit::Contain)
            .into(),
        NotifMediaHandle::Animated { frames } => {
            let frame = &frames[(anim_tick as usize) % frames.len()];
            image(frame.clone())
                .width(Length::Fill)
                .height(Length::Fixed(height))
                .content_fit(ContentFit::Contain)
                .into()
        }
        NotifMediaHandle::Vector(h) => svg(h.clone())
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .into(),
    }
}
