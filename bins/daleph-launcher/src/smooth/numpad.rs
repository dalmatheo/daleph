use iced::event::Event;
use iced::keyboard::key::{Code, Physical};
use iced::keyboard::{self, Key};

pub(crate) fn is_numpad_physical(physical: Physical) -> bool {
    matches!(
        physical,
        Physical::Code(
            Code::Numpad0
                | Code::Numpad1
                | Code::Numpad2
                | Code::Numpad3
                | Code::Numpad4
                | Code::Numpad5
                | Code::Numpad6
                | Code::Numpad7
                | Code::Numpad8
                | Code::Numpad9
                | Code::NumpadDecimal
                | Code::NumpadComma
                | Code::NumpadAdd
                | Code::NumpadSubtract
                | Code::NumpadMultiply
                | Code::NumpadDivide
                | Code::NumpadEqual
        )
    )
}

pub(crate) fn normalize_numpad_event(event: &mut Event) {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        location,
        text,
        ..
    }) = event
    else {
        return;
    };

    if *location == keyboard::Location::Numpad || is_numpad_physical(*physical_key) {
        if let Key::Character(ch) = modified_key {
            *key = Key::Character(ch.clone());
            if text.is_none() {
                *text = Some(ch.clone());
            }
        }
    }
}
