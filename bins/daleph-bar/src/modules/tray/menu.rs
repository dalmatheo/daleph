use super::menu_layout::{MenuMetrics, MenuPalette};
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use daleph_tray::{MenuEntry, MenuKind};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, text, Space};
use iced::{Border, Color, Element, Length};

pub fn menu_view<'a>(
    theme: &ThemeConfig,
    entries: &[MenuEntry],
    can_go_back: bool,
    reveal: f32,
) -> Element<'a, Message> {
    let alpha = reveal.clamp(0.0, 1.0);
    let m = MenuMetrics::from_theme(theme);
    let p = MenuPalette::from_theme(theme, alpha);
    let rows = menu_rows(entries, can_go_back, m, p);
    let panel_style = ui::popup_panel_style_with_alpha(theme, alpha);

    container(ui::themed_scrollable(rows, theme, alpha))
        .padding(m.pad)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme| panel_style)
        .into()
}

fn menu_rows<'a>(
    entries: &[MenuEntry],
    can_go_back: bool,
    m: MenuMetrics,
    p: MenuPalette,
) -> Element<'a, Message> {
    let has_marks = entries
        .iter()
        .any(|e| matches!(e.kind, MenuKind::Check(_) | MenuKind::Radio(_)));
    let has_arrows = entries.iter().any(MenuEntry::has_children);
    let mut rows = column![].spacing(m.row_gap as f32);
    if can_go_back {
        rows = rows.push(back_row(m, p));
        rows = rows.push(menu_separator(p.sep_color, m.sep_h as f32, m.row_pad_x));
    }
    for entry in entries {
        rows = rows.push(entry_item(entry, has_marks, has_arrows, m, p));
    }
    rows.into()
}

fn back_label<'a>(m: MenuMetrics, p: MenuPalette) -> Element<'a, Message> {
    text("Back")
        .size(m.text_sz)
        .font(ui::font_semibold())
        .wrapping(text::Wrapping::None)
        .color(p.secondary_fg)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Vertical::Center)
        .into()
}

fn back_row<'a>(m: MenuMetrics, p: MenuPalette) -> Element<'a, Message> {
    let chevron = text("‹")
        .size(m.chevron_sz + 1.0)
        .shaping(text::Shaping::Advanced)
        .color(p.accent)
        .width(Length::Fixed(m.mark_w))
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);
    let content = row![chevron, back_label(m, p)]
        .spacing(m.content_gap)
        .height(Length::Fill)
        .align_y(Vertical::Center);
    menu_row(
        content.into(),
        Some(Message::TrayMenuBack),
        p.fg,
        p.accent,
        m,
        p.alpha,
    )
}

fn entry_item<'a>(
    entry: &MenuEntry,
    has_marks: bool,
    has_arrows: bool,
    m: MenuMetrics,
    p: MenuPalette,
) -> Element<'a, Message> {
    if entry.kind == MenuKind::Separator {
        return menu_separator(p.sep_color, m.sep_h as f32, m.row_pad_x);
    }
    let label_color = if entry.enabled { p.fg } else { p.muted_fg };
    let content = build_entry_content(entry, has_marks, has_arrows, m, p);
    let message = entry.enabled.then_some(Message::TrayMenuClick(entry.id));
    menu_row(content, message, label_color, p.accent, m, p.alpha)
}

fn build_entry_content<'a>(
    entry: &MenuEntry,
    has_marks: bool,
    has_arrows: bool,
    m: MenuMetrics,
    p: MenuPalette,
) -> Element<'a, Message> {
    let label_color = if entry.enabled { p.fg } else { p.muted_fg };
    let mut content = row![]
        .spacing(m.content_gap)
        .height(Length::Fill)
        .align_y(Vertical::Center);
    if has_marks {
        let color = if entry.enabled { p.accent } else { p.muted_fg };
        content = content.push(mark_cell(entry.kind.clone(), color, m));
    }
    content = content.push(entry_label(&entry.label, label_color, m.text_sz));
    if has_arrows {
        let color = if entry.enabled {
            p.secondary_fg
        } else {
            p.muted_fg
        };
        content = content.push(arrow_cell(entry.has_children(), color, m));
    }
    content.into()
}

fn entry_label<'a>(label: &str, color: Color, text_sz: f32) -> Element<'a, Message> {
    ui::smart_text(label)
        .size(text_sz)
        .font(ui::font_medium())
        .wrapping(text::Wrapping::None)
        .color(color)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Vertical::Center)
        .into()
}

fn mark_cell<'a>(kind: MenuKind, color: Color, m: MenuMetrics) -> Element<'a, Message> {
    let mark = match kind {
        MenuKind::Check(true) => "✓",
        MenuKind::Radio(true) => "●",
        _ => "",
    };
    ui::smart_text(mark)
        .size(m.text_sz)
        .color(color)
        .width(Length::Fixed(m.mark_w))
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

fn arrow_cell<'a>(has_children: bool, color: Color, m: MenuMetrics) -> Element<'a, Message> {
    let arrow = if has_children { "›" } else { "" };
    container(ui::smart_text(arrow).size(m.chevron_sz).color(color))
        .width(Length::Fixed(m.arrow_w))
        .height(Length::Fill)
        .align_x(Horizontal::Right)
        .align_y(Vertical::Center)
        .into()
}

fn menu_separator<'a>(color: Color, height: f32, pad_x: f32) -> Element<'a, Message> {
    let line = container(Space::new(Length::Fill, Length::Fixed(1.0)))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_theme| container::Style {
            background: Some(color.into()),
            ..container::Style::default()
        });

    container(line)
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .padding([0.0, pad_x])
        .center_y(Length::Fixed(height))
        .into()
}

fn menu_row<'a>(
    content: Element<'a, Message>,
    message: Option<Message>,
    fg: Color,
    accent: Color,
    m: MenuMetrics,
    alpha: f32,
) -> Element<'a, Message> {
    let enabled = message.is_some();
    let hover_tint = Color {
        a: ui::HOVER_ALPHA * alpha,
        ..accent
    };
    let mut entry = button(content)
        .width(Length::Fill)
        .height(Length::Fixed(m.row_h as f32))
        .padding([0.0, m.row_pad_x])
        .style(move |_theme, status| menu_row_style(enabled, status, hover_tint, fg, m.radius));
    if let Some(message) = message {
        entry = entry.on_press(message);
    }
    entry.into()
}

fn menu_row_style(
    enabled: bool,
    status: button::Status,
    hover_tint: Color,
    fg: Color,
    radius: f32,
) -> button::Style {
    let hovered = enabled && matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hovered.then(|| hover_tint.into()),
        text_color: fg,
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}
