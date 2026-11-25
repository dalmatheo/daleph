mod assets;
mod header;
mod icons;
mod keys;
mod lifecycle;
mod messages;
mod rows;
mod scroll;
mod state;
mod stream;
mod styles;
mod theme;
mod update;
mod view;

pub use keys::alt_digit_index;
pub use messages::Message;
pub use state::App;

use daleph_theme::ThemeConfig;
use iced::alignment::{Horizontal, Vertical};
use iced::Font;

pub(super) const BASE_WIDTH: f32 = 600.0;
pub(super) const BASE_HEIGHT: f32 = 468.0;
pub(super) const BASE_ROW_HEIGHT: f32 = 48.0;
pub(super) const BASE_IMAGE_ROW_HEIGHT: f32 = 66.0;
pub(super) const BASE_ROW_GAP: f32 = 4.0;
pub(super) const BASE_VIEWPORT_HEIGHT: f32 = 310.0;
pub(super) const MAX_CONCURRENT_THUMB_DECODES: usize = 2;

pub fn prewarm_font_system() {
    use iced::advanced::text::{Paragraph as _, Text};
    use iced::widget::text::{LineHeight, Shaping, Wrapping};
    use iced::{Pixels, Size};

    let _ = <iced::Renderer as iced::advanced::text::Renderer>::Paragraph::with_text(Text {
        content: "A",
        bounds: Size::new(64.0, 24.0),
        size: Pixels(14.0),
        line_height: LineHeight::default(),
        font: Font::DEFAULT,
        horizontal_alignment: Horizontal::Left,
        vertical_alignment: Vertical::Top,
        shaping: Shaping::Basic,
        wrapping: Wrapping::None,
    });
}

pub fn window_size(theme: &ThemeConfig) -> (u32, u32) {
    let sc = theme::scale(theme);
    (
        (BASE_WIDTH * sc).round() as u32,
        (BASE_HEIGHT * sc).round() as u32,
    )
}
