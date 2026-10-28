use crate::Message;
use daleph_wifi::{ConnectionState, WifiStatus};
use iced::widget::svg;
use iced::{Color, Element, Length};
use std::sync::OnceLock;

fn svg_handle(cell: &OnceLock<svg::Handle>, markup: &'static [u8]) -> svg::Handle {
    cell.get_or_init(|| svg::Handle::from_memory(markup))
        .clone()
}

pub(super) fn icon_wifi_full() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M5 12.859a10 10 0 0 1 14 0"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><circle cx="12" cy="20" r="1.2" fill="currentColor" stroke="none"/></svg>"#,
    )
}

pub(super) fn icon_wifi_good() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M2 8.82a15 15 0 0 1 20 0" opacity="0.28"/><path d="M5 12.859a10 10 0 0 1 14 0"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><circle cx="12" cy="20" r="1.2" fill="currentColor" stroke="none"/></svg>"#,
    )
}

pub(super) fn icon_wifi_weak() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M2 8.82a15 15 0 0 1 20 0" opacity="0.25"/><path d="M5 12.859a10 10 0 0 1 14 0" opacity="0.25"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><circle cx="12" cy="20" r="1.2" fill="currentColor" stroke="none"/></svg>"#,
    )
}

pub(super) fn icon_wifi_empty() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M2 8.82a15 15 0 0 1 20 0" opacity="0.32"/><path d="M5 12.859a10 10 0 0 1 14 0" opacity="0.32"/><path d="M8.5 16.429a5 5 0 0 1 7 0" opacity="0.32"/><circle cx="12" cy="20" r="1.2" fill="currentColor" stroke="none"/></svg>"#,
    )
}

pub(super) fn icon_wifi_off() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M2 2l20 20"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><path d="M5 12.859a10 10 0 0 1 5.17-2.69"/><path d="M19 12.859a10 10 0 0 0-2.007-1.523"/><path d="M2 8.82a15 15 0 0 1 4.177-2.643"/><path d="M22 8.82a15 15 0 0 0-11.288-3.764"/><circle cx="12" cy="20" r="1.2" fill="currentColor" stroke="none"/></svg>"#,
    )
}

pub(super) fn icon_ethernet() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="14" rx="2"/><path d="M8 18v2"/><path d="M16 18v2"/><path d="M7 9v2"/><path d="M10.5 9v2"/><path d="M13.5 9v2"/><path d="M17 9v2"/></svg>"#,
    )
}

pub(super) fn icon_lock() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>"#,
    )
}

pub(super) fn icon_refresh() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/></svg>"#,
    )
}

pub(super) fn icon_eye(visible: bool) -> svg::Handle {
    static SHOW: OnceLock<svg::Handle> = OnceLock::new();
    static HIDE: OnceLock<svg::Handle> = OnceLock::new();
    if visible {
        svg_handle(
            &SHOW,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/></svg>"#,
        )
    } else {
        svg_handle(
            &HIDE,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9.88 9.88a3 3 0 1 0 4.24 4.24"/><path d="M10.73 5.08A10.43 10.43 0 0 1 12 5c6.5 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68"/><path d="M6.61 6.61A13.526 13.526 0 0 0 2 12s3.5 7 10 7a9.74 9.74 0 0 0 5.39-1.61"/><path d="M2 2l20 20"/></svg>"#,
        )
    }
}

pub(super) fn icon_sliders() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h10"/><path d="M18 7h2"/><circle cx="16" cy="7" r="2"/><path d="M4 17h4"/><path d="M12 17h8"/><circle cx="10" cy="17" r="2"/></svg>"#,
    )
}

pub(super) fn icon_trash() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M8 6V4h8v2"/><path d="M19 6l-1 14H6L5 6"/></svg>"#,
    )
}

pub(super) fn signal_icon(signal: u8) -> svg::Handle {
    match signal {
        70..=100 => icon_wifi_full(),
        40..=69 => icon_wifi_good(),
        1..=39 => icon_wifi_weak(),
        _ => icon_wifi_empty(),
    }
}

pub fn status_svg_icon(status: &WifiStatus) -> (svg::Handle, bool, bool) {
    match &status.state {
        ConnectionState::Connected => {
            let sig = status.active.as_ref().map_or(80, |a| a.signal);
            (signal_icon(sig), true, true)
        }
        ConnectionState::Connecting(_) => (icon_wifi_good(), true, true),
        ConnectionState::Disabled | ConnectionState::Unavailable => {
            if status.ethernet_connected {
                (icon_ethernet(), false, true)
            } else {
                (icon_wifi_off(), false, false)
            }
        }
        ConnectionState::Disconnected => {
            if status.ethernet_connected {
                (icon_ethernet(), false, true)
            } else {
                (icon_wifi_empty(), false, false)
            }
        }
    }
}

pub(super) fn tinted_svg<'a>(handle: svg::Handle, size: f32, color: Color) -> Element<'a, Message> {
    svg(handle)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}
