use super::numpad::normalize_numpad_event;
use crate::app::{alt_digit_index, Message};
use iced::advanced::layout::Layout;
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::event::{self, Event};
use iced::keyboard::key::{Named, Physical};
use iced::keyboard::{self, Key};
use iced::mouse;
use iced::window;
use iced::{Element, Rectangle};

pub struct KeyInterceptor<'a> {
    inner: Element<'a, Message>,
}

impl<'a> KeyInterceptor<'a> {
    pub fn new(inner: impl Into<Element<'a, Message>>) -> Self {
        Self {
            inner: inner.into(),
        }
    }
}

#[derive(Default)]
struct KeyInterceptorState {
    alt_held: bool,
}

fn map_ctrl_key(ch: &str) -> Option<Message> {
    match ch {
        "n" | "j" => Some(Message::MoveSelection(1)),
        "p" | "k" => Some(Message::MoveSelection(-1)),
        "c" | "g" => Some(Message::Close),
        "u" => Some(Message::ClearQuery),
        "m" => Some(Message::CycleWallpaperTarget),
        _ => None,
    }
}

fn map_shortcut_key(key: &Key, modifiers: keyboard::Modifiers) -> Option<Message> {
    match key {
        Key::Named(Named::Escape) => Some(Message::Close),
        Key::Named(Named::Enter) => Some(Message::ActivateSelected),
        Key::Named(Named::ArrowDown) => Some(Message::MoveSelection(1)),
        Key::Named(Named::ArrowUp) => Some(Message::MoveSelection(-1)),
        Key::Named(Named::PageDown) => Some(Message::MoveSelection(6)),
        Key::Named(Named::PageUp) => Some(Message::MoveSelection(-6)),
        Key::Named(Named::Tab) => Some(Message::CycleMode(modifiers.shift())),
        Key::Named(Named::Delete) if modifiers.shift() || modifiers.control() => {
            Some(Message::DeleteSelectedClip)
        }
        Key::Character(ch) if modifiers.control() => map_ctrl_key(ch.as_str()),
        _ => None,
    }
}

fn handle_key_pressed(
    state: &mut KeyInterceptorState,
    key: &Key,
    physical_key: Physical,
    modifiers: keyboard::Modifiers,
    shell: &mut Shell<'_, Message>,
) -> bool {
    if matches!(key, Key::Named(Named::Alt)) {
        state.alt_held = true;
        return true;
    }
    if modifiers.alt() || state.alt_held {
        if let Some(tab_idx) = alt_digit_index(key, physical_key) {
            shell.publish(Message::SelectModeIndex(tab_idx));
        }
        return true;
    }
    if let Some(msg) = map_shortcut_key(key, modifiers) {
        shell.publish(msg);
        return true;
    }
    false
}

fn handle_window_event(
    state: &mut KeyInterceptorState,
    event: &window::Event,
    shell: &mut Shell<'_, Message>,
) -> bool {
    match event {
        window::Event::Opened { .. } => {
            state.alt_held = false;
            shell.publish(Message::FocusSearch);
            false
        }
        window::Event::Unfocused => {
            state.alt_held = false;
            shell.publish(Message::Close);
            true
        }
        _ => false,
    }
}

fn intercept_event(
    state: &mut KeyInterceptorState,
    event: &Event,
    shell: &mut Shell<'_, Message>,
) -> bool {
    match event {
        Event::Keyboard(keyboard::Event::ModifiersChanged(mods)) => {
            state.alt_held = mods.alt();
            false
        }
        Event::Keyboard(keyboard::Event::KeyReleased { key, modifiers, .. }) => {
            if matches!(key, Key::Named(Named::Alt)) || !modifiers.alt() {
                state.alt_held = false;
            }
            false
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            ..
        }) => handle_key_pressed(state, key, *physical_key, *modifiers, shell),
        Event::Window(win_event) => handle_window_event(state, win_event, shell),
        _ => false,
    }
}

impl<'a> Widget<Message, iced::Theme, iced::Renderer> for KeyInterceptor<'a> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<KeyInterceptorState>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(KeyInterceptorState::default())
    }

    delegate_widget_methods!();

    fn on_event(
        &mut self,
        tree: &mut Tree,
        mut event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> event::Status {
        normalize_numpad_event(&mut event);
        let state = tree.state.downcast_mut::<KeyInterceptorState>();
        if intercept_event(state, &event, shell) {
            return event::Status::Captured;
        }
        self.inner.as_widget_mut().on_event(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        )
    }
}
