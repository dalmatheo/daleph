use super::auth::AuthStage;
use super::messages::{Message, ShortcutAction};
use super::state::{BootArgs, GreeterApp};
use daleph_greeter_core::PowerAction;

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
}
