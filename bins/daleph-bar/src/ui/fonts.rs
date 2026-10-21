use iced::font::Weight;
use iced::Font;

pub fn font_medium() -> Font {
    Font {
        weight: Weight::Medium,
        ..Font::DEFAULT
    }
}

pub fn font_semibold() -> Font {
    Font {
        weight: Weight::Semibold,
        ..Font::DEFAULT
    }
}

pub fn smart_text<'a>(content: impl Into<String>) -> iced::widget::Text<'a> {
    let s = content.into();
    let is_ascii = s.is_ascii();
    let widget = iced::widget::text(s);
    if is_ascii {
        widget
    } else {
        widget.shaping(iced::widget::text::Shaping::Advanced)
    }
}
