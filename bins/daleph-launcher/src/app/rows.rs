use super::icons::{icon_builtin, icon_image, tinted_svg};
use super::messages::Message;
use super::state::{App, CachedIcon, DisplayRow};
use super::styles::{badge_style, row_button_style, thumb_box_style};
use super::theme::{fade, font_medium, font_semibold, Palette};
use daleph_launcher_core::{BuiltinIcon, EntryIcon};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, image, row, svg, text, Space};
use iced::{ContentFit, Element, Length};

fn builtin_icon_view<'a>(kind: BuiltinIcon, selected: bool, p: &Palette) -> Element<'a, Message> {
    let color = if selected { p.accent } else { p.secondary };
    container(tinted_svg(icon_builtin(kind), p.px(20.0), color))
        .width(Length::Fixed(p.px(32.0)))
        .height(Length::Fixed(p.px(32.0)))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

fn row_title_widget<'a>(
    row_data: &'a DisplayRow,
    selected: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let font = if selected {
        font_semibold()
    } else {
        font_medium()
    };
    let mut widget = text(row_data.title_display.as_str())
        .size(p.px(13.5))
        .font(font)
        .wrapping(text::Wrapping::None)
        .color(p.fg);
    if !row_data.title_ascii {
        widget = widget.shaping(text::Shaping::Advanced);
    }
    widget.into()
}

fn row_subtitle_widget<'a>(
    sub: &'a str,
    is_ascii: bool,
    selected: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let color = if selected { p.accent } else { p.muted_fg };
    let mut widget = text(sub)
        .size(p.px(11.0))
        .wrapping(text::Wrapping::None)
        .color(color);
    if !is_ascii {
        widget = widget.shaping(text::Shaping::Advanced);
    }
    widget.into()
}

fn row_text_column<'a>(
    row_data: &'a DisplayRow,
    selected: bool,
    p: &Palette,
) -> Element<'a, Message> {
    let mut col = column![row_title_widget(row_data, selected, p)]
        .spacing(1)
        .width(Length::Fill);
    if let Some(sub) = row_data.subtitle_display.as_deref() {
        col = col.push(row_subtitle_widget(
            sub,
            row_data.subtitle_ascii,
            selected,
            p,
        ));
    }
    col.into()
}

fn row_badge_view<'a>(badge: &'a str, selected: bool, p: &Palette) -> Element<'a, Message> {
    let badge_bg = if selected {
        fade(p.accent, 0.24)
    } else {
        fade(p.fg, 0.08)
    };
    let badge_fg = if selected { p.accent } else { p.muted_fg };
    let r = p.px(6.0);
    container(
        text(badge)
            .size(p.px(10.5))
            .font(font_semibold())
            .color(badge_fg),
    )
    .padding([p.px(3.0), p.px(7.0)])
    .style(move |_| badge_style(badge_bg, r))
    .into()
}

impl App {
    fn thumb_inner<'a>(
        &'a self,
        key: &str,
        cover: bool,
        selected: bool,
        p: &Palette,
    ) -> Element<'a, Message> {
        let fit = if cover {
            ContentFit::Cover
        } else {
            ContentFit::Contain
        };
        match self.assets.thumbs.get(key) {
            Some(Some(handle)) => image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(fit)
                .into(),
            _ => tinted_svg(
                icon_image(),
                p.px(20.0),
                if selected { p.accent } else { p.muted_fg },
            ),
        }
    }

    fn thumbnail_view<'a>(
        &'a self,
        key: &str,
        cover: bool,
        selected: bool,
        p: &Palette,
    ) -> Element<'a, Message> {
        let pal = *p;
        container(self.thumb_inner(key, cover, selected, p))
            .width(Length::Fixed(p.px(86.0)))
            .height(Length::Fixed(p.px(52.0)))
            .padding(if cover { 0 } else { 2 })
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .style(move |_| thumb_box_style(pal))
            .into()
    }

    fn app_icon_view<'a>(
        &'a self,
        name: &str,
        selected: bool,
        p: &Palette,
    ) -> Element<'a, Message> {
        let icon_sz = p.px(24.0);
        let widget: Element<'a, Message> = match self.assets.icons.get(name) {
            Some(Some(CachedIcon::Raster(h))) => image(h.clone())
                .width(Length::Fixed(icon_sz))
                .height(Length::Fixed(icon_sz))
                .into(),
            Some(Some(CachedIcon::Vector(h))) => svg(h.clone())
                .width(Length::Fixed(icon_sz))
                .height(Length::Fixed(icon_sz))
                .into(),
            _ => tinted_svg(
                icon_builtin(BuiltinIcon::App),
                icon_sz,
                if selected { p.accent } else { p.secondary },
            ),
        };
        container(widget)
            .width(Length::Fixed(p.px(32.0)))
            .height(Length::Fixed(p.px(32.0)))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .into()
    }

    fn row_visual<'a>(
        &'a self,
        icon: &'a EntryIcon,
        selected: bool,
        p: &Palette,
    ) -> Element<'a, Message> {
        match icon {
            EntryIcon::ClipImage { clip_id, .. } => {
                self.thumbnail_view(clip_id, false, selected, p)
            }
            EntryIcon::WallpaperThumb { thumb_key, .. } => {
                self.thumbnail_view(thumb_key, true, selected, p)
            }
            EntryIcon::IconName(name) => self.app_icon_view(name, selected, p),
            EntryIcon::Builtin(kind) => builtin_icon_view(*kind, selected, p),
            EntryIcon::None => {
                Space::new(Length::Fixed(p.px(32.0)), Length::Fixed(p.px(32.0))).into()
            }
        }
    }

    fn row_content<'a>(
        &'a self,
        row_data: &'a DisplayRow,
        selected: bool,
        p: &Palette,
    ) -> Element<'a, Message> {
        let entry = &row_data.entry;
        let mut content = row![
            self.row_visual(&entry.icon, selected, p),
            row_text_column(row_data, selected, p),
        ]
        .spacing(p.px(10.0))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Vertical::Center);

        if let Some(badge) = &entry.badge {
            content = content.push(row_badge_view(badge.as_str(), selected, p));
        }
        content.into()
    }

    pub(super) fn entry_row<'a>(
        &'a self,
        idx: usize,
        row_data: &'a DisplayRow,
        selected: bool,
        p: &Palette,
    ) -> Element<'a, Message> {
        let row_h = Self::row_height_for(row_data.has_thumbnail, p.scale);
        let pal = *p;
        button(self.row_content(row_data, selected, p))
            .width(Length::Fill)
            .height(Length::Fixed(row_h))
            .padding([0.0, p.px(10.0)])
            .on_press(Message::ActivateIndex(idx))
            .style(move |_theme, status| row_button_style(pal, selected, status))
            .into()
    }
}
