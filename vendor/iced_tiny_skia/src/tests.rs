use crate::core::alignment;
use crate::core::text::{LineHeight, Paragraph as _, Shaping, Text as CoreText, Wrapping};
use crate::core::{Font, Point, Rectangle, Size, Transformation};
use crate::engine::aligned_rect;
use crate::graphics::text::paragraph::Paragraph;
use crate::graphics::Text;
use crate::layer::text_visible_bounds;
use crate::snap_physical_rect;
use crate::window::compositor::merge_overlapping_damage;

#[test]
fn aligned_rect_handles_all_alignments() {
    let size = Size::new(40.0, 20.0);
    assert_eq!(
        aligned_rect(
            Point::new(100.0, 50.0),
            size,
            alignment::Horizontal::Center,
            alignment::Vertical::Center,
        ),
        Rectangle::new(Point::new(80.0, 40.0), size),
    );
    assert_eq!(
        aligned_rect(
            Point::new(100.0, 50.0),
            size,
            alignment::Horizontal::Right,
            alignment::Vertical::Bottom,
        ),
        Rectangle::new(Point::new(60.0, 30.0), size),
    );
}

#[test]
fn text_visible_bounds_preserves_vertical_center_and_clips_width() {
    let paragraph = Paragraph::with_text(CoreText {
        content: "Very long placeholder string that overflows the text box",
        bounds: Size::new(f32::INFINITY, f32::INFINITY),
        size: 15.0.into(),
        line_height: LineHeight::default(),
        font: Font::DEFAULT,
        horizontal_alignment: alignment::Horizontal::Left,
        vertical_alignment: alignment::Vertical::Center,
        shaping: Shaping::Basic,
        wrapping: Wrapping::None,
    });
    let text_bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(120.0, 30.0));
    let item = Text::Paragraph {
        paragraph: paragraph.downgrade(),
        position: Point::new(text_bounds.x, text_bounds.center_y()),
        color: crate::core::Color::WHITE,
        clip_bounds: text_bounds,
        transformation: Transformation::IDENTITY,
    };

    let visible = text_visible_bounds(&item).expect("visible bounds");
    // Vertically centered text extends above and below center_y (height > min_height/2)
    // and is clipped horizontally to `text_bounds` (+1 px overhang margin).
    assert!(visible.y < text_bounds.center_y());
    assert!(visible.y + visible.height > text_bounds.center_y());
    assert!(visible.width <= text_bounds.width + 2.0);
}

#[test]
fn snap_physical_rect_aligns_outward_and_clamps() {
    let snapped = snap_physical_rect(
        Rectangle::new(Point::new(-0.3, 1.4), Size::new(10.2, 5.1)),
        Size::new(20, 20),
    )
    .expect("valid rect");
    assert_eq!(
        snapped,
        Rectangle::new(Point::new(0.0, 1.0), Size::new(10.0, 6.0)),
    );

    assert!(snap_physical_rect(
        Rectangle::new(Point::new(25.0, 0.0), Size::new(5.0, 5.0)),
        Size::new(20, 20),
    )
    .is_none());
}

#[test]
fn merge_overlapping_damage_combines_intersecting_rects() {
    let a = Rectangle::new(Point::new(0.0, 0.0), Size::new(10.0, 10.0));
    let b = Rectangle::new(Point::new(8.0, 8.0), Size::new(10.0, 10.0));
    let c = Rectangle::new(Point::new(50.0, 50.0), Size::new(10.0, 10.0));

    let merged = merge_overlapping_damage(vec![a, c, b]);
    assert_eq!(merged.len(), 2);
    assert!(merged.contains(&Rectangle::new(Point::new(0.0, 0.0), Size::new(18.0, 18.0))));
    assert!(merged.contains(&c));
}
