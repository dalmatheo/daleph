use crate::Message;
use daleph_system::BluetoothDevice;
use iced::widget::svg;
use iced::{Color, Element, Length};
use std::sync::OnceLock;

fn svg_handle(cell: &OnceLock<svg::Handle>, markup: &'static [u8]) -> svg::Handle {
    cell.get_or_init(|| svg::Handle::from_memory(markup))
        .clone()
}

pub(super) fn icon_bluetooth() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="m7 7 10 10-5 5V2l5 5L7 17"/></svg>"#,
    )
}

pub(super) fn icon_volume(vol: f32, muted: bool) -> svg::Handle {
    static MUTED: OnceLock<svg::Handle> = OnceLock::new();
    static LOW: OnceLock<svg::Handle> = OnceLock::new();
    static HIGH: OnceLock<svg::Handle> = OnceLock::new();
    if muted || vol <= 0.005 {
        svg_handle(
            &MUTED,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="m22 9-6 6"/><path d="m16 9 6 6"/></svg>"#,
        )
    } else if vol < 0.5 {
        svg_handle(
            &LOW,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>"#,
        )
    } else {
        svg_handle(
            &HIGH,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>"#,
        )
    }
}

pub(super) fn icon_mic(muted: bool) -> svg::Handle {
    static ON: OnceLock<svg::Handle> = OnceLock::new();
    static OFF: OnceLock<svg::Handle> = OnceLock::new();
    if muted {
        svg_handle(
            &OFF,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="m2 2 20 20"/><path d="M18.89 13.23A7.12 7.12 0 0 0 19 12v-2"/><path d="M5 10v2a7 7 0 0 0 12 5"/><path d="M15 9.34V5a3 3 0 0 0-5.68-1.33"/><path d="M9 9v3a3 3 0 0 0 5.12 2.12"/><path d="M12 19v3"/></svg>"#,
        )
    } else {
        svg_handle(
            &ON,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="2" width="6" height="11" rx="3"/><path d="M5 10v2a7 7 0 0 0 14 0v-2"/><path d="M12 19v3"/></svg>"#,
        )
    }
}

pub(super) fn icon_sun() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>"#,
    )
}

pub(super) fn icon_keyboard() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="6" width="20" height="12" rx="2"/><path d="M6 10h.01"/><path d="M10 10h.01"/><path d="M14 10h.01"/><path d="M18 10h.01"/><path d="M8 14h8"/></svg>"#,
    )
}

pub(super) fn icon_bell(dnd: bool) -> svg::Handle {
    static ON: OnceLock<svg::Handle> = OnceLock::new();
    static OFF: OnceLock<svg::Handle> = OnceLock::new();
    if dnd {
        svg_handle(
            &OFF,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M8.7 3A6 6 0 0 1 18 8a21.3 21.3 0 0 0 .6 5"/><path d="M17 17H3s3-2 3-9a4.67 4.67 0 0 1 .3-1.7"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/><path d="m2 2 20 20"/></svg>"#,
        )
    } else {
        svg_handle(
            &ON,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/></svg>"#,
        )
    }
}

pub(super) fn icon_battery(charging: bool) -> svg::Handle {
    static NORMAL: OnceLock<svg::Handle> = OnceLock::new();
    static CHARGING: OnceLock<svg::Handle> = OnceLock::new();
    if charging {
        svg_handle(
            &CHARGING,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="7" width="16" height="10" rx="2"/><path d="M22 11v2"/><path d="m11 7-3 5h4l-3 5"/></svg>"#,
        )
    } else {
        svg_handle(
            &NORMAL,
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="7" width="16" height="10" rx="2"/><path d="M22 11v2"/><path d="M6 11v2"/><path d="M10 11v2"/></svg>"#,
        )
    }
}

pub(super) fn icon_power() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/></svg>"#,
    )
}

pub(super) fn icon_reboot() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/></svg>"#,
    )
}

pub(super) fn icon_sleep() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>"#,
    )
}

pub(super) fn icon_lock() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>"#,
    )
}

pub(super) fn icon_logout() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="m16 17 5-5-5-5"/><path d="M21 12H9"/></svg>"#,
    )
}

pub(super) fn icon_trash() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M8 6V4h8v2"/><path d="M19 6l-1 14H6L5 6"/></svg>"#,
    )
}

pub(super) fn icon_headphones() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M3 18v-6a9 9 0 0 1 18 0v6"/><path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3Z"/><path d="M3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3Z"/></svg>"#,
    )
}

pub(super) fn icon_close() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#,
    )
}

pub(super) fn icon_chevron_left() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#,
    )
}

pub(super) fn icon_chevron_right() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#,
    )
}

pub(super) fn icon_check() -> svg::Handle {
    static H: OnceLock<svg::Handle> = OnceLock::new();
    svg_handle(
        &H,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#,
    )
}

pub(super) fn bt_device_icon(dev: &BluetoothDevice) -> svg::Handle {
    match dev.icon.as_deref() {
        Some(i) if i.contains("audio") || i.contains("head") => icon_headphones(),
        _ => icon_bluetooth(),
    }
}

pub(super) fn tinted_svg<'a>(handle: svg::Handle, size: f32, color: Color) -> Element<'a, Message> {
    svg(handle)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}
