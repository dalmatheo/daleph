use super::*;
use std::time::{Duration, Instant};

#[test]
fn fades_in_and_out() {
    let mut anim = Animator::default();
    let t0 = Instant::now();

    anim.set_hover(HoverId::Clock, true);
    assert!(anim.is_animating());
    anim.tick(t0);
    anim.tick(t0 + Duration::from_millis(50));
    let halfway = anim.hover(HoverId::Clock);
    assert!(halfway > 0.0 && halfway < 1.0);

    for i in 2..12 {
        anim.tick(t0 + Duration::from_millis(50 * i));
    }
    assert_eq!(anim.hover(HoverId::Clock), 1.0);
    assert!(!anim.is_animating());

    anim.set_hover(HoverId::Clock, false);
    let t1 = t0 + Duration::from_millis(700);
    for i in 0..10 {
        anim.tick(t1 + Duration::from_millis(40 * i));
    }
    assert_eq!(anim.hover(HoverId::Clock), 0.0);
    assert!(anim.entries.is_empty());
}

#[test]
fn immediate_values_do_not_trigger_timer() {
    let mut anim = Animator::default();
    anim.set_immediate(AnimId::WorkspaceActive(1), 1.0);
    assert_eq!(anim.value(AnimId::WorkspaceActive(1)), 1.0);
    assert!(!anim.is_animating());
}

#[test]
fn mix_endpoints() {
    let a = Color::from_rgb(0.0, 0.0, 0.0);
    let b = Color::from_rgb(1.0, 1.0, 1.0);
    assert_eq!(mix(a, b, 0.0), a);
    assert_eq!(mix(a, b, 1.0), b);
}

#[test]
fn clear_popup_keeps_bar_hovers() {
    let mut anim = Animator::default();
    anim.set_hover(HoverId::Clock, true);
    anim.set_hover(HoverId::TrayMenuItem(1), true);
    anim.set_hover(HoverId::CalendarNext, true);
    anim.clear_popup();

    assert!(anim.get(AnimId::Hover(HoverId::Clock)).is_some());
    assert!(anim.get(AnimId::Hover(HoverId::TrayMenuItem(1))).is_none());
    assert!(anim.get(AnimId::Hover(HoverId::CalendarNext)).is_none());
}

#[test]
fn fade_out_bar_hovers_resets_bar_pill_targets_to_zero() {
    let mut anim = Animator::default();
    anim.set_immediate(AnimId::Hover(HoverId::System), 1.0);
    anim.set_immediate(AnimId::Hover(HoverId::Clock), 1.0);
    anim.set_immediate(AnimId::WorkspaceActive(1), 1.0);

    anim.fade_out_bar_hovers();
    assert_eq!(
        anim.get(AnimId::Hover(HoverId::System)).unwrap().target,
        0.0
    );
    assert_eq!(anim.get(AnimId::Hover(HoverId::Clock)).unwrap().target, 0.0);
    assert_eq!(anim.get(AnimId::WorkspaceActive(1)).unwrap().target, 1.0);
    assert!(anim.is_animating());
}
