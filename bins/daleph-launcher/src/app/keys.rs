use iced::keyboard::key::{Code, Physical};
use iced::keyboard::Key;

fn physical_digit_index(physical: Physical) -> Option<usize> {
    let Physical::Code(code) = physical else {
        return None;
    };
    match code {
        Code::Digit1 | Code::Numpad1 => Some(0),
        Code::Digit2 | Code::Numpad2 => Some(1),
        Code::Digit3 | Code::Numpad3 => Some(2),
        Code::Digit4 | Code::Numpad4 => Some(3),
        Code::Digit5 | Code::Numpad5 => Some(4),
        Code::Digit6 | Code::Numpad6 => Some(5),
        Code::Digit7 | Code::Numpad7 => Some(6),
        Code::Digit8 | Code::Numpad8 => Some(7),
        Code::Digit9 | Code::Numpad9 => Some(8),
        _ => None,
    }
}

fn char_digit_index(key: &Key) -> Option<usize> {
    let Key::Character(s) = key else {
        return None;
    };
    match s.as_str() {
        "1" | "&" => Some(0),
        "2" | "é" => Some(1),
        "3" | "\"" => Some(2),
        "4" | "'" => Some(3),
        "5" | "(" => Some(4),
        "6" | "-" => Some(5),
        "7" | "è" => Some(6),
        "8" | "_" => Some(7),
        "9" | "ç" => Some(8),
        _ => None,
    }
}

pub fn alt_digit_index(key: &Key, physical: Physical) -> Option<usize> {
    physical_digit_index(physical).or_else(|| char_digit_index(key))
}
