use super::theme::{fade, mix, Palette};
use iced::widget::{button, container, text_input};
use iced::{Border, Color};

pub(super) fn panel_style(p: Palette, outer_radius: f32) -> container::Style {
    container::Style {
        background: Some(p.panel_bg.into()),
        border: Border {
            color: p.panel_border,
            width: 1.2,
            radius: outer_radius.into(),
        },
        ..container::Style::default()
    }
}

pub(super) fn error_banner_style(p: Palette) -> container::Style {
    container::Style {
        background: Some(fade(p.danger, 0.16).into()),
        border: Border {
            color: fade(p.danger, 0.45),
            width: 1.0,
            radius: p.radius.into(),
        },
        ..container::Style::default()
    }
}

pub(super) fn search_input_style(p: Palette) -> text_input::Style {
    text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: Border::default(),
        icon: p.muted_fg,
        placeholder: p.muted_fg,
        value: p.fg,
        selection: fade(p.accent, 0.35),
    }
}

pub(super) fn search_box_style(p: Palette) -> container::Style {
    container::Style {
        background: Some(p.surface.into()),
        border: Border {
            color: fade(p.accent, 0.45),
            width: 1.0,
            radius: p.radius.into(),
        },
        ..container::Style::default()
    }
}

pub(super) fn clear_button_style(p: Palette, status: button::Status) -> button::Style {
    let bg = matches!(status, button::Status::Hovered | button::Status::Pressed)
        .then(|| fade(p.accent, 0.18).into());
    button::Style {
        background: bg,
        border: Border {
            radius: p.px(12.0).into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

pub(super) fn danger_button_style(p: Palette, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => fade(p.danger, 0.26),
        _ => fade(p.danger, 0.14),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: p.danger,
        border: Border {
            color: fade(p.danger, 0.42),
            width: 1.0,
            radius: p.radius.into(),
        },
        ..button::Style::default()
    }
}

pub(super) fn mode_pill_style(p: Palette, active: bool, status: button::Status) -> button::Style {
    let bg = if active { p.accent } else { p.surface };
    let hover = if active {
        mix(p.accent, Color::WHITE, 0.12)
    } else {
        fade(p.accent, 0.18)
    };
    let fill = if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        hover
    } else {
        bg
    };
    button::Style {
        background: Some(fill.into()),
        text_color: if active { p.on_accent } else { p.secondary },
        border: Border {
            color: if active { p.accent } else { p.surface_border },
            width: 1.0,
            radius: p.px(12.0).into(),
        },
        ..button::Style::default()
    }
}

pub(super) fn thumb_box_style(p: Palette) -> container::Style {
    container::Style {
        background: Some(p.surface.into()),
        border: Border {
            color: p.surface_border,
            width: 1.0,
            radius: p.px(6.0).into(),
        },
        ..container::Style::default()
    }
}

pub(super) fn badge_style(bg: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(bg.into()),
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

fn accent_border(p: Palette, alpha: f32) -> Border {
    Border {
        color: fade(p.accent, alpha),
        width: 1.0,
        radius: p.radius.into(),
    }
}

pub(super) fn row_button_style(
    p: Palette,
    selected: bool,
    status: button::Status,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let (background, border) = if selected {
        (Some(fade(p.accent, 0.18).into()), accent_border(p, 0.55))
    } else if hovered {
        (Some(fade(p.accent, 0.10).into()), accent_border(p, 0.25))
    } else {
        (None, Border::default())
    };
    button::Style {
        background,
        text_color: p.fg,
        border,
        ..button::Style::default()
    }
}
