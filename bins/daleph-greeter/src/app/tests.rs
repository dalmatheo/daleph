use super::auth::{cooldown_secs_for_failures, AuthEvent, AuthStage};
use super::messages::{Message, ShortcutAction};
use super::state::{BootArgs, GreeterApp};
use super::streams::map_window_event;
use daleph_greeter_core::{LockIndicators, PowerAction, SessionEntry, SessionType};
use iced::keyboard::{self, key::Named, Key};
use iced::{event, window, Event};

fn preview_app() -> GreeterApp {
    GreeterApp::init_state(BootArgs {
        config_path: None,
        theme_path: None,
        background_path: None,
        initial_user: Some("alice".into()),
        preview: true,
    })
}

#[test]
fn cycles_keyboard_layouts_and_sessions() {
    let mut app = preview_app();
    if app.layouts.len() > 1 {
        let first = app.layout_idx;
        let _ = app.update(Message::CycleLayout);
        assert_ne!(app.layout_idx, first);
    }

    if app.sessions.len() > 1 {
        let first = app.session_idx;
        let _ = app.update(Message::Shortcut(ShortcutAction::CycleSession));
        assert_ne!(app.session_idx, first);
    }
}

#[test]
fn power_confirmation_sets_and_clears_pending_action() {
    let mut app = preview_app();
    assert_eq!(app.pending_power, None);

    let _ = app.update(Message::RequestPower(PowerAction::Reboot));
    assert_eq!(app.pending_power, Some(PowerAction::Reboot));

    let _ = app.update(Message::Shortcut(ShortcutAction::Escape));
    assert_eq!(app.pending_power, None);

    let _ = app.update(Message::RequestPower(PowerAction::PowerOff));
    let _ = app.update(Message::ConfirmPower);
    assert_eq!(app.pending_power, None);
    assert!(app
        .banner
        .as_deref()
        .is_some_and(|b| b.contains("systemctl poweroff")));
}

#[test]
fn handles_preview_submit_validation() {
    let mut app = preview_app();
    app.username_input.clear();
    let _ = app.update(Message::Submit);
    assert!(app.banner_is_error);
    assert_eq!(app.auth_stage, AuthStage::Idle);

    let _ = app.update(Message::SelectUser("alice".into()));
    let _ = app.update(Message::PasswordChanged("secret".into()));
    assert_eq!(app.username_input, "alice");
    assert_eq!(app.password_input.as_str(), "secret");
}

#[test]
fn applies_cooldown_on_repeated_auth_failures_and_resets_on_user_switch() {
    assert_eq!(cooldown_secs_for_failures(1), 0);
    assert_eq!(cooldown_secs_for_failures(2), 0);
    assert_eq!(cooldown_secs_for_failures(3), 3);
    assert_eq!(cooldown_secs_for_failures(4), 5);
    assert_eq!(cooldown_secs_for_failures(6), 10);

    let mut app = preview_app();
    app.sessions = vec![
        SessionEntry {
            id: "hyprland".into(),
            name: "Hyprland".into(),
            exec: "start-hyprland".into(),
            desktop_names: None,
            session_type: SessionType::Wayland,
        },
        SessionEntry {
            id: "sway".into(),
            name: "Sway".into(),
            exec: "sway".into(),
            desktop_names: None,
            session_type: SessionType::Wayland,
        },
    ];
    app.saved_state.record_login("alice", "Hyprland");
    app.saved_state.record_login("bob", "Sway");
    let _ = app.update(Message::SelectUser("alice".into()));
    assert_eq!(app.session_idx, 0);
    let auth_gen = app.auth_gen;

    let _ = app.update(Message::AuthEvent(
        auth_gen,
        AuthEvent::Failed("Bad password".into()),
    ));
    assert_eq!(app.failed_attempts, 1);
    assert!(!app.is_locked_out());

    let _ = app.update(Message::AuthEvent(
        auth_gen,
        AuthEvent::Failed("Bad password".into()),
    ));
    let _ = app.update(Message::AuthEvent(
        auth_gen,
        AuthEvent::Failed("Bad password".into()),
    ));
    assert_eq!(app.failed_attempts, 3);
    assert!(app.is_locked_out());
    assert_eq!(app.lockout_remaining, 3);

    let _ = app.update(Message::SelectUser("bob".into()));
    assert_eq!(app.session_idx, 1);
    assert_eq!(app.failed_attempts, 0);
    assert!(!app.is_locked_out());
}

#[test]
fn syncs_lock_indicators_even_when_captured_and_streams_fingerprint_prompts() {
    let mut app = preview_app();
    let wid = window::Id::unique();
    let caps_ev = Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(Named::CapsLock),
        modified_key: Key::Named(Named::CapsLock),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::CapsLock),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
    });
    assert!(matches!(
        map_window_event(caps_ev, event::Status::Captured, wid),
        Some(Message::SyncLocks)
    ));
    let mod_ev = Event::Keyboard(keyboard::Event::ModifiersChanged(
        keyboard::Modifiers::empty(),
    ));
    assert!(matches!(
        map_window_event(mod_ev, event::Status::Captured, wid),
        Some(Message::SyncLocks)
    ));
    let f2_ev = Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(Named::F2),
        modified_key: Key::Named(Named::F2),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::F2),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
    });
    assert!(matches!(
        map_window_event(f2_ev, event::Status::Captured, wid),
        Some(Message::Shortcut(ShortcutAction::CycleLayout))
    ));
    let _ = app.update(Message::SyncLocks);

    let synced = LockIndicators {
        caps_lock: true,
        num_lock: true,
    };
    let _ = app.update(Message::LockIndicatorsSynced(synced));
    assert_eq!(app.locks, synced);

    app.auth_stage = AuthStage::Authenticating;
    let g = app.auth_gen;
    let _ = app.update(Message::AuthEvent(
        g,
        AuthEvent::Info("Place your finger on the reader...".into()),
    ));
    assert_eq!(
        app.banner.as_deref(),
        Some("Place your finger on the reader...")
    );
    assert!(!app.banner_is_error);

    let _ = app.update(Message::CancelAuth);
    assert_eq!(app.auth_stage, AuthStage::Idle);
    assert_ne!(app.auth_gen, g);
    let _ = app.update(Message::AuthEvent(
        g,
        AuthEvent::Failed("stale event".into()),
    ));
    assert_eq!(app.failed_attempts, 0);
}
