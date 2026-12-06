use super::messages::Message;
use iced::widget::svg;
use iced::{Color, Element, Length};
use std::sync::OnceLock;

const SVG_USER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8" r="4"/><path d="M20 21a8 8 0 0 0-16 0"/></svg>"#;
const SVG_LOCK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>"#;
const SVG_EYE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/></svg>"#;
const SVG_EYE_OFF: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9.9 4.2A10.4 10.4 0 0 1 12 4c6.5 0 10 8 10 8a17 17 0 0 1-3.1 4.4"/><path d="M6.6 6.6A16.5 16.5 0 0 0 2 12s3.5 8 10 8a9.8 9.8 0 0 0 5.4-1.6"/><path d="m2 2 20 20"/></svg>"#;
const SVG_KEYBOARD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="5" width="20" height="14" rx="2"/><path d="M6 9h.01M10 9h.01M14 9h.01M18 9h.01M6 13h.01M10 13h.01M14 13h.01M18 13h.01M7 16h10"/></svg>"#;
const SVG_LAYERS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2 2 7l10 5 10-5-10-5Z"/><path d="m2 17 10 5 10-5"/><path d="m2 12 10 5 10-5"/></svg>"#;
const SVG_IMAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-4-4-11 10"/></svg>"#;
const SVG_CHEVRON_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#;
const SVG_CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const SVG_SUSPEND: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>"#;
const SVG_REBOOT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-3-6.7"/><path d="M21 3v6h-6"/></svg>"#;
const SVG_POWER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77 0"/></svg>"#;
const SVG_FINGERPRINT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 10a2 2 0 0 0-2 2c0 1.02-.1 2.51-.26 4"/><path d="M14 13.12c0 2.38 0 6.38-1 8.88"/><path d="M17.29 21.02c.12-.6.43-2.3.5-3.02"/><path d="M2 12a10 10 0 0 1 18-6"/><path d="M2 16h.01"/><path d="M21.8 16c.2-2 .13-5.99-.8-8"/><path d="M5 19.5C5.5 18 6 15 6 12a6 6 0 0 1 .34-2"/><path d="M8.65 22c.21-.66.45-1.32.57-2"/><path d="M9 6.8a6 6 0 0 1 9 5.2v2"/></svg>"#;

fn cached(cell: &OnceLock<svg::Handle>, bytes: &'static [u8]) -> svg::Handle {
    cell.get_or_init(|| svg::Handle::from_memory(bytes)).clone()
}

pub(super) fn tinted<'a>(handle: svg::Handle, size: f32, color: Color) -> Element<'a, Message> {
    svg(handle)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}

pub(super) fn icon_user() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_USER)
}

pub(super) fn icon_lock() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_LOCK)
}

pub(super) fn icon_eye(visible: bool) -> svg::Handle {
    static ON: OnceLock<svg::Handle> = OnceLock::new();
    static OFF: OnceLock<svg::Handle> = OnceLock::new();
    if visible {
        cached(&ON, SVG_EYE)
    } else {
        cached(&OFF, SVG_EYE_OFF)
    }
}

pub(super) fn icon_keyboard() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_KEYBOARD)
}

pub(super) fn icon_layers() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_LAYERS)
}

pub(super) fn icon_image() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_IMAGE)
}

pub(super) fn icon_chevron_left() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_CHEVRON_LEFT)
}

pub(super) fn icon_chevron_right() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_CHEVRON_RIGHT)
}

pub(super) fn icon_suspend() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_SUSPEND)
}

pub(super) fn icon_reboot() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_REBOOT)
}

pub(super) fn icon_power() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_POWER)
}

pub(super) fn icon_fingerprint() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    cached(&H, SVG_FINGERPRINT)
}
