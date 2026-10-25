use super::{Module, ViewContext};
use crate::animation::{AnimId, Animator, HoverId};
use crate::{locale, ui, Message};
use daleph_theme::ThemeConfig;
use iced::alignment::Vertical;
use iced::mouse::Interaction;
use iced::widget::{container, mouse_area, text};
use iced::{Border, Color, Element, Length};

#[derive(Debug, Default)]
pub struct Clock {
    text: String,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            text: locale::current_time(),
        }
    }

    fn label_text(&self, font_size: f32, fg: Color) -> text::Text<'_> {
        let mut label = text(self.text.as_str())
            .size(font_size)
            .font(ui::font_medium())
            .color(fg)
            .height(Length::Fill)
            .align_y(Vertical::Center);
        if !self.text.is_ascii() {
            label = label.shaping(text::Shaping::Advanced);
        }
        label
    }
}

fn pill_appearance(theme: &ThemeConfig, anim: &Animator, radius: f32) -> (Color, Border) {
    let accent = Color {
        a: 1.0,
        ..ui::iced_color(theme.accent)
    };
    let hover_t = anim.hover(HoverId::Clock);
    let open_t = anim.value(AnimId::ClockOpen);
    let alpha = (ui::OPEN_TINT_ALPHA * open_t).max(ui::HOVER_ALPHA * hover_t);
    let tint = Color { a: alpha, ..accent };
    let border = if open_t > 0.01 {
        Border {
            color: Color {
                a: 0.45 * open_t,
                ..accent
            },
            width: 1.0,
            radius: radius.into(),
        }
    } else {
        Border {
            radius: radius.into(),
            ..Border::default()
        }
    };
    (tint, border)
}

impl Module for Clock {
    fn update(&mut self, message: &Message) -> bool {
        if matches!(message, Message::Tick) {
            self.text = locale::current_time();
            true
        } else {
            false
        }
    }

    fn view(&self, ctx: &ViewContext<'_>) -> Element<'_, Message> {
        let height = ui::item_height(ctx.theme);
        let font_size = (height * 0.56).round().max(13.0);
        let pad_x = (height * 0.40).round().max(10.0);
        let fg = ui::iced_color(ctx.theme.bar_background().text_color);
        let (tint, border) = pill_appearance(ctx.theme, ctx.anim, ui::pill_radius(height));

        let label = container(self.label_text(font_size, fg))
            .padding([0.0, pad_x])
            .height(Length::Fixed(height))
            .center_y(Length::Fixed(height))
            .style(move |_theme| container::Style {
                background: Some(tint.into()),
                border,
                ..container::Style::default()
            });

        mouse_area(label)
            .on_press(Message::ToggleCalendar(ctx.bar_idx))
            .on_enter(Message::BarHover(ctx.bar_idx, HoverId::Clock, true))
            .on_exit(Message::BarHover(ctx.bar_idx, HoverId::Clock, false))
            .interaction(Interaction::Pointer)
            .into()
    }
}
