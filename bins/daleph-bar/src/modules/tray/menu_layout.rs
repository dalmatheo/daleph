use crate::ui;
use daleph_theme::ThemeConfig;
use daleph_tray::MenuEntry;
use iced::Color;

const ROW_HEIGHT: u32 = 32;
const SEPARATOR_HEIGHT: u32 = 11;
const ROW_GAP: u32 = 2;
const MIN_WIDTH: f32 = 196.0;
const MAX_WIDTH: f32 = 360.0;
const MAX_HEIGHT: u32 = 520;
const ROW_PAD_X: f32 = 10.0;
const ROW_CONTENT_SPACING: f32 = 8.0;
const MARK_WIDTH: f32 = 16.0;
const ARROW_WIDTH: f32 = 14.0;

#[derive(Clone, Copy)]
pub(super) struct MenuMetrics {
    pub(super) pad: f32,
    pub(super) row_h: u32,
    pub(super) sep_h: u32,
    pub(super) row_gap: u32,
    pub(super) row_pad_x: f32,
    pub(super) content_gap: f32,
    pub(super) mark_w: f32,
    pub(super) arrow_w: f32,
    pub(super) text_sz: f32,
    pub(super) chevron_sz: f32,
    pub(super) radius: f32,
}

impl MenuMetrics {
    pub(super) fn from_theme(theme: &ThemeConfig) -> Self {
        Self {
            pad: theme.metrics.padding,
            row_h: ui::su(theme, ROW_HEIGHT),
            sep_h: ui::su(theme, SEPARATOR_HEIGHT),
            row_gap: ui::su(theme, ROW_GAP),
            row_pad_x: ui::s(theme, ROW_PAD_X),
            content_gap: ui::s(theme, ROW_CONTENT_SPACING),
            mark_w: ui::s(theme, MARK_WIDTH),
            arrow_w: ui::s(theme, ARROW_WIDTH),
            text_sz: ui::s(theme, 13.0),
            chevron_sz: ui::s(theme, 15.0),
            radius: ui::inner_radius(theme),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct MenuPalette {
    pub(super) fg: Color,
    pub(super) muted_fg: Color,
    pub(super) secondary_fg: Color,
    pub(super) accent: Color,
    pub(super) sep_color: Color,
    pub(super) alpha: f32,
}

impl MenuPalette {
    pub(super) fn from_theme(theme: &ThemeConfig, alpha: f32) -> Self {
        Self {
            fg: ui::fade(ui::iced_color(theme.foreground), alpha),
            muted_fg: ui::fade(ui::iced_color(theme.foreground.with_opacity(0.42)), alpha),
            secondary_fg: ui::fade(ui::iced_color(theme.foreground.with_opacity(0.70)), alpha),
            accent: ui::fade(
                Color {
                    a: 1.0,
                    ..ui::iced_color(theme.accent)
                },
                alpha,
            ),
            sep_color: ui::fade(ui::iced_color(theme.muted.with_opacity(0.9)), alpha),
            alpha,
        }
    }
}

pub fn menu_popup_size(theme: &ThemeConfig, entries: &[MenuEntry]) -> (u32, u32) {
    let m = MenuMetrics::from_theme(theme);
    let has_submenus = daleph_tray::has_any_submenu(entries);
    let has_toggles = daleph_tray::has_any_toggle(entries);
    let width = menu_width(theme, entries, m, has_toggles, has_submenus);
    let height = menu_height(theme, entries, m, has_submenus);
    (width, height)
}

fn menu_height(
    theme: &ThemeConfig,
    entries: &[MenuEntry],
    m: MenuMetrics,
    has_submenus: bool,
) -> u32 {
    let back_header = if has_submenus {
        m.row_h + m.row_gap + m.sep_h + m.row_gap
    } else {
        0
    };
    let content_h = daleph_tray::max_level_height(entries, m.row_h, m.sep_h, m.row_gap);
    let total = (2.0 * m.pad).ceil() as u32 + 4 + back_header + content_h;
    total.min(ui::su(theme, MAX_HEIGHT))
}

fn menu_width(
    theme: &ThemeConfig,
    entries: &[MenuEntry],
    m: MenuMetrics,
    has_toggles: bool,
    has_submenus: bool,
) -> u32 {
    let mark_extra = if has_toggles {
        m.mark_w + m.content_gap
    } else {
        0.0
    };
    let arrow_extra = if has_submenus {
        m.arrow_w + m.content_gap
    } else {
        0.0
    };
    let raw = daleph_tray::longest_label(entries) as f32 * (8.4 * ui::scale(theme))
        + 2.0 * m.pad
        + 2.0 * m.row_pad_x
        + mark_extra
        + arrow_extra
        + ui::s(theme, 18.0);
    raw.clamp(ui::s(theme, MIN_WIDTH), ui::s(theme, MAX_WIDTH))
        .ceil() as u32
}
