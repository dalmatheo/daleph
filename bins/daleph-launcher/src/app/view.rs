use super::messages::Message;
use super::state::App;
use super::styles::{error_banner_style, panel_style};
use super::theme::{fade, font_medium, font_semibold, themed_smooth_scrollable, Palette};
use super::BASE_ROW_GAP;
use crate::smooth::KeyInterceptor;
use daleph_launcher_core::LauncherMode;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, row, text, Space};
use iced::{Element, Length, Padding};

fn error_banner<'a>(err: &'a str, p: Palette) -> Element<'a, Message> {
    container(text(err).size(p.px(11.5)).color(p.danger))
        .width(Length::Fill)
        .padding([p.px(6.0), p.px(10.0)])
        .style(move |_| error_banner_style(p))
        .into()
}

fn empty_state_copy(mode: LauncherMode) -> (&'static str, &'static str) {
    match mode {
        LauncherMode::Calc => (
            "Calculator ready",
            "Try 2 + 2, (1920*1080)/1000, sqrt(144), 0xff + 1, or 200 * 15%",
        ),
        LauncherMode::Clipboard => (
            "Clipboard history is empty",
            "Make sure cliphist is recording (`wl-paste --watch cliphist store`).",
        ),
        LauncherMode::Web => (
            "Web Search",
            "Type any query, a URL, or a shortcut (`g`, `ddg`, `yt`, `wiki`, `gh`, `aw`).",
        ),
        LauncherMode::Wallpapers => (
            "No wallpapers found",
            "Add jpg/png/webp/gif files to ~/Pictures/Wallpapers (or `wallpaper_dir` in launcher.jsonc).",
        ),
        _ => (
            "No matches",
            "Try a different query, or Alt+2 Calc, Alt+3 Clipboard, Alt+4 Web, Alt+5 Wallpapers.",
        ),
    }
}

fn empty_results_view<'a>(mode: LauncherMode, p: &Palette) -> Element<'a, Message> {
    let (title, sub) = empty_state_copy(mode);
    container(
        column![
            text(title)
                .size(p.px(14.0))
                .font(font_semibold())
                .color(p.fg),
            text(sub).size(p.px(11.5)).color(p.muted_fg),
        ]
        .spacing(p.px(4.0))
        .align_x(Horizontal::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .into()
}

fn footer_hints(mode: LauncherMode) -> &'static str {
    match mode {
        LauncherMode::Clipboard => {
            "Enter Copy  |  Shift+Del Remove  |  Alt+1..5 Tabs  |  Esc Close"
        }
        LauncherMode::Web => "Enter Search  |  g / ddg / yt / wiki / gh / aw  |  Alt+1..5 Tabs",
        LauncherMode::Wallpapers => {
            "Enter Apply (awww)  |  Ctrl+M Target Monitor  |  Alt+1..5 Tabs"
        }
        _ => "Enter Run  |  Up/Down Move  |  Alt+1..5 / Tab Switch  |  Esc Close",
    }
}

fn footer_divider<'a>(p: &Palette) -> Element<'a, Message> {
    let divider_color = fade(p.surface_border, 0.7);
    container(Space::new(Length::Fill, Length::Fixed(1.0)))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(divider_color.into()),
            ..container::Style::default()
        })
        .into()
}

impl App {
    fn panel_body(&self, p: &Palette) -> Element<'_, Message> {
        let mut inner = column![self.search_bar_view(p), self.mode_tabs_view(p)]
            .spacing(p.px(10.0))
            .width(Length::Fill);
        if let Some(err) = &self.error {
            inner = inner.push(error_banner(err.as_str(), *p));
        }
        inner
            .push(
                container(self.results_view(p))
                    .width(Length::Fill)
                    .height(Length::Fill),
            )
            .push(self.footer_view(p))
            .into()
    }

    pub fn view(&self, window: iced::window::Id) -> Element<'_, Message> {
        if !self.visible || self.window_id.is_some_and(|id| id != window) {
            return Space::new(Length::Fill, Length::Fill).into();
        }
        let p = self.theme_state.palette;
        let outer_radius = self.theme_state.theme.metrics.border_radius;
        let panel = container(self.panel_body(&p))
            .padding(p.px(14.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| panel_style(p, outer_radius));

        Element::new(KeyInterceptor::new(panel))
    }

    fn results_view(&self, p: &Palette) -> Element<'_, Message> {
        if self.rows.is_empty() {
            return empty_results_view(self.mode, p);
        }
        let mut list = column![].spacing(p.px(BASE_ROW_GAP)).width(Length::Fill);
        for (idx, row_data) in self.rows.iter().enumerate() {
            list = list.push(self.entry_row(idx, row_data, idx == self.selected, p));
        }
        let padded = container(list).width(Length::Fill).padding(Padding {
            top: 0.0,
            right: p.px(8.0),
            bottom: 0.0,
            left: 0.0,
        });
        themed_smooth_scrollable(padded, self.list_id.clone(), &self.theme_state.theme)
    }

    fn footer_view(&self, p: &Palette) -> Element<'_, Message> {
        let count = self.rows.len().to_string();
        let meta = row![
            text(footer_hints(self.mode))
                .size(p.px(10.5))
                .color(p.muted_fg)
                .width(Length::Fill),
            text(count)
                .size(p.px(10.5))
                .font(font_medium())
                .color(p.muted_fg),
        ]
        .padding(Padding {
            top: p.px(6.0),
            right: p.px(2.0),
            bottom: 0.0,
            left: p.px(2.0),
        })
        .align_y(Vertical::Center);

        column![footer_divider(p), meta].width(Length::Fill).into()
    }
}
