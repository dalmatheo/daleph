use super::numpad::normalize_numpad_event;
use crate::app::alt_digit_index;
use iced::event::Event;
use iced::keyboard::key::{Code, Named, NativeCode, Physical};
use iced::keyboard::{self, Key};

fn numpad_key_press(key: Key, modified_key: Key, text: Option<&str>) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key: Physical::Code(Code::Numpad8),
        location: keyboard::Location::Numpad,
        modifiers: keyboard::Modifiers::empty(),
        text: text.map(Into::into),
    })
}

#[test]
fn normalizes_numlocked_numpad_digits_and_keeps_unlocked_navigation() {
    let mut locked = numpad_key_press(
        Key::Named(Named::ArrowUp),
        Key::Character("8".into()),
        Some("8"),
    );
    normalize_numpad_event(&mut locked);
    match locked {
        Event::Keyboard(keyboard::Event::KeyPressed { key, text, .. }) => {
            assert_eq!(key, Key::Character("8".into()));
            assert_eq!(text.as_deref(), Some("8"));
        }
        _ => panic!("expected KeyPressed"),
    }

    let mut unlocked =
        numpad_key_press(Key::Named(Named::ArrowUp), Key::Named(Named::ArrowUp), None);
    normalize_numpad_event(&mut unlocked);
    match unlocked {
        Event::Keyboard(keyboard::Event::KeyPressed { key, text, .. }) => {
            assert_eq!(key, Key::Named(Named::ArrowUp));
            assert!(text.is_none());
        }
        _ => panic!("expected KeyPressed"),
    }
}

#[test]
fn alt_digit_index_supports_qwerty_azerty_and_numpad() {
    let unid = Physical::Unidentified(NativeCode::Unidentified);
    assert_eq!(
        alt_digit_index(&Key::Character("&".into()), Physical::Code(Code::Digit1)),
        Some(0)
    );
    assert_eq!(alt_digit_index(&Key::Character("é".into()), unid), Some(1));
    assert_eq!(
        alt_digit_index(&Key::Character("3".into()), Physical::Code(Code::Numpad3)),
        Some(2)
    );
    assert_eq!(alt_digit_index(&Key::Character("4".into()), unid), Some(3));
    assert_eq!(
        alt_digit_index(&Key::Character("a".into()), Physical::Code(Code::KeyA)),
        None
    );
}
