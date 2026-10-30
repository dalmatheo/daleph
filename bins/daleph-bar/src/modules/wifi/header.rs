use super::icons::{icon_refresh, icon_wifi_full, tinted_svg};
use super::messages::{WifiFeedback, WifiMessage};
use super::palette::Palette;
use super::state::{WifiState, WifiView};
use super::widgets::{flat_hover_button, icon_button, radio_switch, secondary_button};
use crate::{ui, Message};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, container, row, text, Space};
use iced::{Element, Length};

pub(super) fn header_bar<'a>(
    state: &WifiState,
    p: &Palette,
    root_back: Option<Message>,
) -> Element<'a, Message> {
    row![
        container(header_left(state, p, root_back))
            .width(Length::Fill)
            .align_y(Vertical::Center),
        header_right(state, p),
    ]
    .height(Length::Fixed(p.px(28.0)))
    .align_y(Vertical::Center)
    .into()
}

fn header_left<'a>(
    state: &WifiState,
    p: &Palette,
    root_back: Option<Message>,
) -> Element<'a, Message> {
    match &state.view {
        WifiView::Networks => networks_header_left(root_back, p),
        WifiView::Connect(form) => {
            let title = if form.editable_ssid {
                "Hidden Network"
            } else {
                &form.req.ssid
            };
            back_header_to(title, Message::Wifi(WifiMessage::ShowNetworks), p)
        }
        WifiView::Details => back_header_to(
            "Connection Details",
            Message::Wifi(WifiMessage::ShowNetworks),
            p,
        ),
        WifiView::Saved => back_header_to(
            "Saved Networks",
            Message::Wifi(WifiMessage::ShowNetworks),
            p,
        ),
    }
}

fn networks_header_left<'a>(root_back: Option<Message>, p: &Palette) -> Element<'a, Message> {
    if let Some(back_msg) = root_back {
        return back_header_to("Wi-Fi", back_msg, p);
    }
    row![
        tinted_svg(icon_wifi_full(), p.px(16.0), p.accent),
        text("Wi-Fi")
            .size(p.px(15.0))
            .font(ui::font_semibold())
            .shaping(text::Shaping::Advanced)
            .color(p.fg),
    ]
    .spacing(p.px(8.0))
    .align_y(Vertical::Center)
    .into()
}

fn header_right<'a>(state: &WifiState, p: &Palette) -> Element<'a, Message> {
    let mut right = row![].spacing(p.px(6.0)).align_y(Vertical::Center);

    if matches!(state.view, WifiView::Networks) && state.status.available && state.status.enabled {
        let scan_color = if state.scanning {
            p.accent
        } else {
            p.secondary
        };
        right = right.push(icon_button(
            tinted_svg(icon_refresh(), p.px(14.0), scan_color),
            (!state.scanning).then_some(Message::Wifi(WifiMessage::Rescan)),
            p,
        ));
    }

    if state.status.available {
        right = right.push(radio_switch(
            state.status.enabled,
            state.busy.is_none(),
            Message::Wifi(WifiMessage::ToggleRadio),
            p,
        ));
    }

    right = right.push(close_button(p));
    right.into()
}

fn close_button<'a>(p: &Palette) -> Element<'a, Message> {
    let glyph = text("×")
        .size(p.px(16.0))
        .shaping(text::Shaping::Advanced)
        .color(p.secondary)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into();
    icon_button(glyph, Some(Message::Wifi(WifiMessage::ClosePopup)), p)
}

fn back_header_to<'a>(title: &str, on_press: Message, p: &Palette) -> Element<'a, Message> {
    button(
        row![
            text("‹")
                .size(p.px(17.0))
                .shaping(text::Shaping::Advanced)
                .color(p.accent),
            text(title.to_string())
                .size(p.px(14.0))
                .font(ui::font_semibold())
                .shaping(text::Shaping::Advanced)
                .wrapping(text::Wrapping::None)
                .color(p.fg),
        ]
        .spacing(p.px(6.0))
        .align_y(Vertical::Center),
    )
    .padding([2.0, p.px(6.0)])
    .on_press(on_press)
    .style(flat_hover_button(p.accent, p.fg, p.radius, p.alpha))
    .into()
}

pub(super) fn feedback_banner<'a>(state: &WifiState, p: &Palette) -> Option<Element<'a, Message>> {
    if let Some(busy) = &state.busy {
        return Some(busy_banner(busy, p));
    }
    let (msg, fg, bg, border) = match state.feedback.as_ref()? {
        WifiFeedback::Info(m) => (
            m,
            p.accent,
            ui::fade(p.accent, 0.14),
            ui::fade(p.accent, 0.38),
        ),
        WifiFeedback::Error(m) => (m, p.danger, p.danger_bg, ui::fade(p.danger, 0.45)),
    };
    let style = p.card_style(bg, border);
    Some(
        container(feedback_row(msg, fg, p))
            .width(Length::Fill)
            .padding([7, 10])
            .style(move |_theme| style)
            .into(),
    )
}

fn feedback_row<'a>(msg: &str, fg: iced::Color, p: &Palette) -> Element<'a, Message> {
    row![
        text(msg.to_string())
            .size(12)
            .font(ui::font_medium())
            .shaping(text::Shaping::Advanced)
            .color(fg)
            .width(Length::Fill),
        button(
            text("×")
                .size(13)
                .shaping(text::Shaping::Advanced)
                .color(fg)
        )
        .padding([0, 4])
        .on_press(Message::Wifi(WifiMessage::DismissFeedback))
        .style(flat_hover_button(fg, fg, 6.0, p.alpha)),
    ]
    .spacing(6)
    .align_y(Vertical::Center)
    .into()
}

fn busy_banner<'a>(busy: &str, p: &Palette) -> Element<'a, Message> {
    let style = p.card_style(ui::fade(p.accent, 0.14), ui::fade(p.accent, 0.40));
    container(
        text(busy.to_string())
            .size(12)
            .font(ui::font_medium())
            .shaping(text::Shaping::Advanced)
            .color(p.accent),
    )
    .width(Length::Fill)
    .padding([7, 10])
    .style(move |_theme| style)
    .into()
}

pub(super) fn footer_bar<'a>(state: &WifiState, p: &Palette) -> Element<'a, Message> {
    let saved_label = format!("Saved ({})", state.saved.len());
    row![
        secondary_button(
            "+ Hidden network",
            (state.status.available && state.status.enabled)
                .then_some(Message::Wifi(WifiMessage::OpenHiddenForm)),
            p,
        ),
        Space::new(Length::Fill, Length::Shrink),
        secondary_button(&saved_label, Some(Message::Wifi(WifiMessage::ShowSaved)), p),
    ]
    .align_y(Vertical::Center)
    .into()
}
