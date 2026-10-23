mod animator;
#[cfg(test)]
mod tests;
mod types;

pub use animator::Animator;
pub use types::{
    AnimId, Easing, HoverId, OPEN_INDICATOR_DURATION, WORKSPACE_ACTIVE_DURATION,
    WORKSPACE_OCCUPIED_DURATION,
};

use crate::Message;
use iced::widget::mouse_area;
use iced::{Color, Element};

pub fn bar_hoverable<'a>(
    content: impl Into<Element<'a, Message>>,
    bar_idx: usize,
    id: HoverId,
) -> Element<'a, Message> {
    mouse_area(content)
        .on_enter(Message::BarHover(bar_idx, id, true))
        .on_exit(Message::BarHover(bar_idx, id, false))
        .into()
}

pub fn popup_hoverable<'a>(
    content: impl Into<Element<'a, Message>>,
    id: HoverId,
) -> Element<'a, Message> {
    mouse_area(content)
        .on_enter(Message::PopupHover(id, true))
        .on_exit(Message::PopupHover(id, false))
        .into()
}

pub fn hoverable<'a>(
    content: impl Into<Element<'a, Message>>,
    id: HoverId,
) -> Element<'a, Message> {
    popup_hoverable(content, id)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}
