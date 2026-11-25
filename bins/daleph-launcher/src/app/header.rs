use super::icons::{icon_close, icon_search, tinted_svg};
use super::messages::Message;
use super::state::App;
use super::styles::{
    clear_button_style, danger_button_style, mode_pill_style, search_box_style, search_input_style,
};
use super::theme::{fade, font_medium, font_semibold, Palette};
use daleph_launcher_core::{LauncherMode, WallpaperTarget};
use iced::alignment::Vertical;
use iced::widget::{button, container, row, text, text_input, Space};
use iced::{Element, Length};

static TAB_NUMS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

fn clear_query_button<'a>(p: Palette) -> Element<'a, Message> {
    button(tinted_svg(icon_close(), p.px(13.0), p.secondary))
        .padding(p.px(4.0))
        .on_press(Message::ClearQuery)
        .style(move |_, status| clear_button_style(p, status))
        .into()
}

fn wipe_clipboard_button<'a>(p: Palette) -> Element<'a, Message> {
    button(
        text("Wipe")
            .size(p.px(11.0))
            .font(font_semibold())
            .color(p.danger),
    )
    .padding([p.px(4.0), p.px(9.0)])
    .on_press(Message::WipeClipboard)
    .style(move |_, status| danger_button_style(p, status))
    .into()
}

fn monitor_target_button<'a>(target: &WallpaperTarget, p: Palette) -> Element<'a, Message> {
    let (label, active) = match target {
        WallpaperTarget::AllMonitors => ("Out: All".to_string(), false),
        WallpaperTarget::Monitor(m) => (format!("Out: {m}"), true),
    };
    let fg = if active { p.on_accent } else { p.secondary };
    button(
        text(label)
            .size(p.px(11.0))
            .font(font_semibold())
            .wrapping(text::Wrapping::None)
            .color(fg),
    )
    .padding([p.px(4.0), p.px(9.0)])
    .on_press(Message::CycleWallpaperTarget)
    .style(move |_, status| mode_pill_style(p, active, status))
    .into()
}

fn mode_pill_content<'a>(
    num: &'static str,
    label: String,
    active: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let (fg, num_fg, label_font) = if active {
        (p.on_accent, fade(p.on_accent, 0.72), font_semibold())
    } else {
        (p.secondary, p.muted_fg, font_medium())
    };
    row![
        text(num)
            .size(p.px(10.0))
            .font(font_semibold())
            .color(num_fg),
        text(label)
            .size(p.px(11.5))
            .font(label_font)
            .wrapping(text::Wrapping::None)
            .color(fg),
    ]
    .spacing(p.px(5.0))
    .align_y(Vertical::Center)
    .into()
}

impl App {
    fn search_placeholder(&self) -> &str {
        match self.mode {
            LauncherMode::All => "Search apps, = math, cb clip, w web, wp wallpapers...",
            LauncherMode::Apps => "Search applications...",
            LauncherMode::Calc => "Type math: (1920*1080)/1000, sqrt(144), 0xff + 1...",
            LauncherMode::Clipboard => "Search clipboard history (text & images)...",
            LauncherMode::Web => "Search the web (or `yt`, `gh`, `aw`, `wiki` + query)...",
            LauncherMode::Wallpapers => "Search wallpapers or pick Random per Monitor...",
            LauncherMode::Custom(idx) => self
                .engine
                .custom
                .get(idx)
                .map(|e| e.config().name.as_str())
                .unwrap_or("Search extension..."),
        }
    }

    fn search_input(&self, p: Palette) -> Element<'_, Message> {
        text_input(self.search_placeholder(), &self.query)
            .id(self.search_id.clone())
            .on_input(Message::QueryChanged)
            .on_submit(Message::ActivateSelected)
            .size(p.px(15.0))
            .padding([p.px(9.0), p.px(4.0)])
            .width(Length::Fill)
            .style(move |_, _| search_input_style(p))
            .into()
    }

    pub(super) fn search_bar_view(&self, p: &Palette) -> Element<'_, Message> {
        let pal = *p;
        let mut search_row = row![
            tinted_svg(icon_search(), p.px(17.0), p.accent),
            self.search_input(pal),
        ]
        .spacing(p.px(8.0))
        .align_y(Vertical::Center)
        .width(Length::Fill);

        if !self.query.is_empty() {
            search_row = search_row.push(clear_query_button(pal));
        }

        container(search_row)
            .width(Length::Fill)
            .padding([0.0, p.px(12.0)])
            .style(move |_| search_box_style(pal))
            .into()
    }

    fn mode_tab_label(&self, mode: LauncherMode) -> String {
        match mode {
            LauncherMode::All => "All".to_string(),
            LauncherMode::Apps => "Apps".to_string(),
            LauncherMode::Calc => "Calc".to_string(),
            LauncherMode::Clipboard => {
                let count = self.engine.clipboard.as_ref().map_or(0, |c| c.len());
                if count == 0 {
                    "Clipboard".to_string()
                } else {
                    format!("Clipboard ({count})")
                }
            }
            LauncherMode::Web => "Web".to_string(),
            LauncherMode::Wallpapers => "Wallpapers".to_string(),
            LauncherMode::Custom(ci) => self
                .engine
                .custom
                .get(ci)
                .map(|e| e.config().name.clone())
                .unwrap_or_else(|| "Ext".to_string()),
        }
    }

    pub(super) fn mode_tabs_view(&self, p: &Palette) -> Element<'_, Message> {
        let mut tabs = row![].spacing(p.px(6.0)).align_y(Vertical::Center);
        for (idx, &mode) in self.available_modes.iter().enumerate() {
            let num_str = TAB_NUMS.get(idx).copied().unwrap_or("");
            tabs = tabs.push(self.mode_pill(num_str, self.mode_tab_label(mode), mode, p));
        }

        let mut bar = row![tabs, Space::with_width(Length::Fill)].align_y(Vertical::Center);
        let has_clip = self.mode == LauncherMode::Clipboard
            && self
                .engine
                .clipboard
                .as_ref()
                .is_some_and(|c| !c.is_empty());
        if has_clip {
            bar = bar.push(wipe_clipboard_button(*p));
        }
        if self.mode == LauncherMode::Wallpapers {
            if let Some(wp) = &self.engine.wallpapers {
                if wp.monitors().len() > 1 {
                    bar = bar.push(monitor_target_button(wp.target(), *p));
                }
            }
        }
        bar.width(Length::Fill).into()
    }

    fn mode_pill<'a>(
        &self,
        num: &'static str,
        label: String,
        mode: LauncherMode,
        p: &Palette,
    ) -> Element<'a, Message> {
        let active = self.mode == mode;
        let pal = *p;
        button(mode_pill_content(num, label, active, p))
            .padding([p.px(4.0), p.px(10.0)])
            .on_press(Message::SelectMode(mode))
            .style(move |_, status| mode_pill_style(pal, active, status))
            .into()
    }
}
