use super::messages::Message;
use daleph_launcher_core::BuiltinIcon;
use iced::widget::svg;
use iced::{Color, Element, Length};
use std::sync::OnceLock;

const SVG_SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>"#;

const SVG_CLOSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#;

const SVG_IMAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.1-3.1a2 2 0 0 0-2.8 0L6 21"/></svg>"#;

const SVG_APP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>"#;

const SVG_CALC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="2" width="16" height="20" rx="2"/><path d="M8 6h8"/><path d="M8 11h2"/><path d="M14 11h2"/><path d="M8 15h2"/><path d="M14 15h2"/><path d="M8 19h8"/></svg>"#;

const SVG_CLIPBOARD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="8" y="2" width="8" height="4" rx="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="M9 12h6"/><path d="M9 16h4"/></svg>"#;

const SVG_WEB: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M2 12h20"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>"#;

const SVG_TERMINAL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="16" rx="2"/><path d="m7 9 3 3-3 3"/><path d="M13 15h4"/></svg>"#;

const SVG_EXTENSION: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2 2 7l10 5 10-5-10-5Z"/><path d="m2 17 10 5 10-5"/><path d="m2 12 10 5 10-5"/></svg>"#;

const SVG_WALLPAPER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2"/><circle cx="8" cy="8.5" r="1.5"/><path d="m22 14-5-5-8 8"/><path d="M8 21h8"/><path d="M12 17v4"/></svg>"#;

const SVG_SHUFFLE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M16 3h5v5"/><path d="M4 20 21 3"/><path d="M21 16v5h-5"/><path d="m15 15 6 6"/><path d="m4 4 5 5"/></svg>"#;

fn svg_handle(cell: &OnceLock<svg::Handle>, markup: &'static [u8]) -> svg::Handle {
    cell.get_or_init(|| svg::Handle::from_memory(markup))
        .clone()
}

pub(super) fn tinted_svg<'a>(handle: svg::Handle, size: f32, color: Color) -> Element<'a, Message> {
    svg(handle)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}

pub(super) fn icon_search() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(&H, SVG_SEARCH)
}

pub(super) fn icon_close() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(&H, SVG_CLOSE)
}

pub(super) fn icon_image() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(&H, SVG_IMAGE)
}

pub(super) fn icon_builtin(kind: BuiltinIcon) -> svg::Handle {
    static APP: OnceLock<svg::Handle> = OnceLock::new();
    static CALC: OnceLock<svg::Handle> = OnceLock::new();
    static CLIP: OnceLock<svg::Handle> = OnceLock::new();
    static WEB: OnceLock<svg::Handle> = OnceLock::new();
    static WALL: OnceLock<svg::Handle> = OnceLock::new();
    static SHUFFLE: OnceLock<svg::Handle> = OnceLock::new();
    static TERM: OnceLock<svg::Handle> = OnceLock::new();
    static EXT: OnceLock<svg::Handle> = OnceLock::new();

    match kind {
        BuiltinIcon::App => svg_handle(&APP, SVG_APP),
        BuiltinIcon::Calc => svg_handle(&CALC, SVG_CALC),
        BuiltinIcon::Clipboard => svg_handle(&CLIP, SVG_CLIPBOARD),
        BuiltinIcon::Web => svg_handle(&WEB, SVG_WEB),
        BuiltinIcon::Wallpaper => svg_handle(&WALL, SVG_WALLPAPER),
        BuiltinIcon::Shuffle => svg_handle(&SHUFFLE, SVG_SHUFFLE),
        BuiltinIcon::Terminal => svg_handle(&TERM, SVG_TERMINAL),
        BuiltinIcon::Extension => svg_handle(&EXT, SVG_EXTENSION),
    }
}
