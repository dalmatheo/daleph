use super::grid::month_grid;
use super::layout::{CalendarLayout, CalendarPalette};
use super::Calendar;
use crate::animation::{hoverable, Animator, HoverId};
use crate::{locale, ui, Message};
use daleph_theme::ThemeConfig;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, text, Column, Row, Space};
use iced::{Border, Color, Element, Length};

#[derive(Clone, Copy)]
struct CalendarCtx<'a> {
    anim: &'a Animator,
    layout: CalendarLayout,
    palette: CalendarPalette,
}

impl Calendar {
    pub fn view<'a>(
        &self,
        theme: &ThemeConfig,
        anim: &Animator,
        reveal: f32,
    ) -> Element<'a, Message> {
        let alpha = reveal.clamp(0.0, 1.0);
        let ctx = CalendarCtx {
            anim,
            layout: CalendarLayout::from_theme(theme),
            palette: CalendarPalette::from_theme(theme, alpha),
        };
        let panel_style = ui::popup_panel_style_with_alpha(theme, alpha);
        let content = column![
            self.header_row(ctx),
            self.weekday_row(ctx),
            self.weeks_grid(ctx)
        ]
        .spacing(ctx.layout.gap * 2.0);

        container(content)
            .padding(ctx.layout.pad)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| panel_style)
            .into()
    }

    fn header_row<'a>(&self, ctx: CalendarCtx<'_>) -> Element<'a, Message> {
        let prev = ui::smart_text("‹").size(ctx.layout.nav_sz);
        let next = ui::smart_text("›").size(ctx.layout.nav_sz);
        let title = ui::smart_text(locale::month_title(self.year, self.month))
            .size(ctx.layout.title_sz)
            .font(ui::font_semibold());
        row![
            header_button(
                prev,
                Message::CalendarPrevious,
                HoverId::CalendarPrevious,
                ctx
            ),
            header_button(title, Message::CalendarToday, HoverId::CalendarTitle, ctx),
            header_button(next, Message::CalendarNext, HoverId::CalendarNext, ctx),
        ]
        .spacing(ctx.layout.gap)
        .align_y(Vertical::Center)
        .into()
    }

    fn weekday_row<'a>(&self, ctx: CalendarCtx<'_>) -> Element<'a, Message> {
        let first = if self.sunday_first { 0 } else { 1 };
        let cells = (0..7).map(|i| {
            let label = ui::smart_text(locale::weekday_short((first + i) % 7))
                .size(ctx.layout.weekday_sz)
                .font(ui::font_medium())
                .color(ctx.palette.muted_fg);
            centered_cell(label, ctx.layout)
        });
        Row::with_children(cells).spacing(ctx.layout.gap).into()
    }

    fn weeks_grid<'a>(&self, ctx: CalendarCtx<'_>) -> Element<'a, Message> {
        let (today_y, today_m, today_d) = locale::today();
        let is_this_month = self.year == today_y && self.month == today_m;
        let rows = month_grid(self.year, self.month, self.sunday_first)
            .into_iter()
            .map(|week| {
                let cells = week
                    .into_iter()
                    .map(|c| day_cell(c, is_this_month, today_d, ctx));
                Row::with_children(cells).spacing(ctx.layout.gap).into()
            });
        Column::with_children(rows).spacing(ctx.layout.gap).into()
    }
}

fn header_button<'a>(
    content: iced::widget::Text<'a>,
    message: Message,
    id: HoverId,
    ctx: CalendarCtx<'_>,
) -> Element<'a, Message> {
    let alpha = ui::HOVER_ALPHA * ctx.anim.hover(id) * ctx.palette.alpha;
    let tint = Color {
        a: alpha,
        ..ctx.palette.accent
    };
    let (width, radius) = header_button_geometry(id, ctx.layout);
    let inner = content
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);
    let btn = button(inner)
        .padding(0)
        .width(width)
        .height(Length::Fixed(ctx.layout.cell_h))
        .on_press(message)
        .style(move |_theme, _status| flat_button(tint, ctx.palette.fg, radius));
    hoverable(btn, id)
}

fn header_button_geometry(id: HoverId, layout: CalendarLayout) -> (Length, f32) {
    if id == HoverId::CalendarTitle {
        (Length::Fill, layout.btn_radius)
    } else {
        (Length::Fixed(layout.cell_h), layout.cell_radius)
    }
}

fn centered_cell<'a>(
    content: impl Into<Element<'a, Message>>,
    l: CalendarLayout,
) -> Element<'a, Message> {
    container(content)
        .width(Length::Fixed(l.cell_w))
        .height(Length::Fixed(l.cell_h))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

fn day_cell<'a>(
    cell: Option<u32>,
    is_this_month: bool,
    today_d: u32,
    ctx: CalendarCtx<'_>,
) -> Element<'a, Message> {
    let Some(day) = cell else {
        let (w, h) = (
            Length::Fixed(ctx.layout.cell_w),
            Length::Fixed(ctx.layout.cell_h),
        );
        return Space::new(w, h).into();
    };
    let is_today = is_this_month && day == today_d;
    let style = day_cell_style(is_today, ctx.palette.accent, ctx.layout.cell_radius);

    container(day_text(day, is_today, ctx))
        .width(Length::Fixed(ctx.layout.cell_w))
        .height(Length::Fixed(ctx.layout.cell_h))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(move |_theme| style)
        .into()
}

fn day_text<'a>(day: u32, is_today: bool, ctx: CalendarCtx<'_>) -> iced::widget::Text<'a> {
    let (color, font) = if is_today {
        (ctx.palette.on_accent, ui::font_semibold())
    } else {
        (ctx.palette.fg, ui::font_medium())
    };
    text(day.to_string())
        .size(ctx.layout.day_sz)
        .font(font)
        .color(color)
}

fn day_cell_style(is_today: bool, accent: Color, radius: f32) -> container::Style {
    container::Style {
        background: is_today.then(|| accent.into()),
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

fn flat_button(tint: Color, fg: Color, radius: f32) -> button::Style {
    button::Style {
        background: Some(tint.into()),
        text_color: fg,
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}
