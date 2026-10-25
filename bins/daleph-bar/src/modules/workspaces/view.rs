use super::Workspaces;
use crate::animation::{bar_hoverable, mix, AnimId, Animator, HoverId};
use crate::modules::ViewContext;
use crate::{ui, Message};
use daleph_theme::ThemeConfig;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, row, text};
use iced::{Border, Color, Element, Length};

const ACTIVE_EXPAND_PX: f32 = 6.0;

const WS_LABELS: [&str; 20] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20",
];

#[derive(Clone, Copy)]
struct PillMetrics {
    size: f32,
    radius: f32,
    font_size: f32,
    expand_px: f32,
}

impl PillMetrics {
    fn from_theme(theme: &ThemeConfig) -> Self {
        let size = ui::item_height(theme);
        Self {
            size,
            radius: ui::pill_radius(size),
            font_size: (size * 0.54).round().max(12.0),
            expand_px: (size * 0.22).round().max(ACTIVE_EXPAND_PX),
        }
    }
}

#[derive(Clone, Copy)]
struct PillPalette {
    accent: Color,
    full_fg: Color,
    active_fg: Color,
    empty_bg: Color,
    empty_fg: Color,
    occupied_bg: Color,
    occupied_border: Color,
    hover_bg: Color,
}

impl PillPalette {
    fn from_theme(theme: &ThemeConfig) -> Self {
        let accent = Color {
            a: 1.0,
            ..ui::iced_color(theme.accent)
        };
        let muted = Color {
            a: 1.0,
            ..ui::iced_color(theme.muted)
        };
        let full_fg = ui::iced_color(theme.foreground.with_opacity(theme.opacity.foreground));
        Self {
            accent,
            full_fg,
            active_fg: ui::on_color(theme.accent, theme),
            empty_bg: ui::fade(muted, 0.32),
            empty_fg: ui::fade(full_fg, 0.45),
            occupied_bg: ui::fade(mix(muted, accent, 0.28), 0.85),
            occupied_border: ui::fade(accent, 0.42),
            hover_bg: ui::fade(accent, 0.40),
        }
    }
}

pub(super) fn render_workspaces<'a>(
    ws: &Workspaces,
    ctx: &ViewContext<'_>,
) -> Element<'a, Message> {
    let metrics = PillMetrics::from_theme(ctx.theme);
    let palette = PillPalette::from_theme(ctx.theme);
    let mut items = row![]
        .spacing(ctx.theme.metrics.spacing)
        .align_y(Vertical::Center);
    let base = ws.base_raw();

    for offset in 0..ws.workspaces_per_monitor {
        let raw_id = base + offset;
        let display_num = ws.to_display_num(raw_id);
        let is_active = raw_id == ws.active_raw;
        items = items.push(workspace_pill(
            raw_id,
            display_num,
            is_active,
            ctx.anim,
            ctx.bar_idx,
            metrics,
            palette,
        ));
    }
    items.into()
}

fn workspace_pill<'a>(
    raw_id: u32,
    display_num: u32,
    is_active: bool,
    anim: &Animator,
    bar_idx: usize,
    m: PillMetrics,
    p: PillPalette,
) -> Element<'a, Message> {
    let act = anim.value(AnimId::WorkspaceActive(raw_id));
    let occ = anim.value(AnimId::WorkspaceOccupied(raw_id));
    let (bg, fg) = pill_colors(p, act, occ, anim.hover(HoverId::Workspace(raw_id)));
    let border = pill_border(p.occupied_border, m.radius, act, occ);
    let label = pill_label(display_num, is_active, m.font_size, fg);
    let style = pill_button_style(bg, fg, border);

    let pill = button(label)
        .padding(0)
        .width(Length::Fixed(m.size + m.expand_px * act))
        .height(Length::Fixed(m.size))
        .on_press(Message::WorkspaceClicked(raw_id))
        .style(move |_theme, _status| style);
    bar_hoverable(pill, bar_idx, HoverId::Workspace(raw_id))
}

fn pill_button_style(bg: Color, fg: Color, border: Border) -> button::Style {
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border,
        ..Default::default()
    }
}

fn pill_colors(
    palette: PillPalette,
    active_t: f32,
    occupied_t: f32,
    hover_t: f32,
) -> (Color, Color) {
    let unfocused_bg = mix(palette.empty_bg, palette.occupied_bg, occupied_t);
    let unfocused_fg = mix(palette.empty_fg, palette.full_fg, occupied_t);
    let unfocused_bg = mix(unfocused_bg, palette.hover_bg, hover_t);
    let unfocused_fg = mix(unfocused_fg, palette.full_fg, hover_t);
    let active_bg = mix(palette.accent, Color::WHITE, 0.14 * hover_t);

    (
        mix(unfocused_bg, active_bg, active_t),
        mix(unfocused_fg, palette.active_fg, active_t),
    )
}

fn pill_border(occupied_border: Color, radius: f32, active_t: f32, occupied_t: f32) -> Border {
    let ring_alpha = occupied_t * (1.0 - active_t);
    if ring_alpha > 0.01 {
        Border {
            color: ui::fade(occupied_border, ring_alpha),
            width: 1.0,
            radius: radius.into(),
        }
    } else {
        Border {
            radius: radius.into(),
            ..Border::default()
        }
    }
}

fn pill_label<'a>(
    display_num: u32,
    is_active: bool,
    font_size: f32,
    fg_color: Color,
) -> text::Text<'a> {
    let widget = if let Some(&static_str) = WS_LABELS.get(display_num.saturating_sub(1) as usize) {
        text(static_str)
    } else {
        text(display_num.to_string())
    };
    widget
        .size(font_size)
        .font(if is_active {
            ui::font_semibold()
        } else {
            ui::font_medium()
        })
        .color(fg_color)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
}
