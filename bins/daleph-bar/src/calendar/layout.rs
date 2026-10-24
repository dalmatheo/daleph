use crate::ui;
use daleph_theme::ThemeConfig;
use iced::Color;

const CELL_W: f32 = 32.0;
const CELL_H: f32 = 32.0;
const GAP: f32 = 2.0;

#[derive(Clone, Copy)]
pub(super) struct CalendarLayout {
    pub(super) cell_w: f32,
    pub(super) cell_h: f32,
    pub(super) gap: f32,
    pub(super) pad: f32,
    pub(super) nav_sz: f32,
    pub(super) title_sz: f32,
    pub(super) weekday_sz: f32,
    pub(super) day_sz: f32,
    pub(super) btn_radius: f32,
    pub(super) cell_radius: f32,
}

impl CalendarLayout {
    pub(super) fn from_theme(theme: &ThemeConfig) -> Self {
        let cell_h = ui::s(theme, CELL_H);
        Self {
            cell_w: ui::s(theme, CELL_W),
            cell_h,
            gap: ui::s(theme, GAP).max(2.0),
            pad: theme.metrics.padding * 1.25,
            nav_sz: ui::s(theme, 16.0),
            title_sz: ui::s(theme, 14.0),
            weekday_sz: ui::s(theme, 12.0),
            day_sz: ui::s(theme, 13.0),
            btn_radius: ui::inner_radius(theme),
            cell_radius: ui::pill_radius(cell_h),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct CalendarPalette {
    pub(super) fg: Color,
    pub(super) muted_fg: Color,
    pub(super) accent: Color,
    pub(super) on_accent: Color,
    pub(super) alpha: f32,
}

impl CalendarPalette {
    pub(super) fn from_theme(theme: &ThemeConfig, alpha: f32) -> Self {
        Self {
            fg: ui::fade(ui::iced_color(theme.foreground), alpha),
            muted_fg: ui::fade(ui::iced_color(theme.foreground.with_opacity(0.5)), alpha),
            accent: ui::fade(
                Color {
                    a: 1.0,
                    ..ui::iced_color(theme.accent)
                },
                alpha,
            ),
            on_accent: ui::fade(ui::on_color(theme.accent, theme), alpha),
            alpha,
        }
    }
}

pub fn popup_size(theme: &ThemeConfig) -> (u32, u32) {
    let layout = CalendarLayout::from_theme(theme);
    let width = 7.0 * layout.cell_w + 6.0 * layout.gap + 2.0 * layout.pad + 2.0;
    let height = 2.0 * layout.pad + 8.0 * layout.cell_h + 9.0 * layout.gap + 2.0;
    (width.ceil() as u32, height.ceil() as u32)
}
