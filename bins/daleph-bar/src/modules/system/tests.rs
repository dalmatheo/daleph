use super::*;
use crate::modules::wifi::{ConnectForm, WifiView};
use daleph_system::PowerAction;

#[test]
fn escape_cancels_power_confirm_then_navigates_back_to_dashboard() {
    let mut sys = SystemState::default();
    let mut wifi = WifiState::default();

    sys.pending_power = Some(PowerAction::Shutdown);
    assert!(!sys.handle_escape(&mut wifi));
    assert!(sys.pending_power.is_none());

    sys.view = SystemView::Wifi;
    wifi.view = WifiView::Connect(Box::new(ConnectForm::for_hidden()));
    assert!(!sys.handle_escape(&mut wifi)); // Connect -> Wifi Networks
    assert_eq!(sys.view, SystemView::Wifi);
    assert!(!sys.handle_escape(&mut wifi)); // Wifi Networks -> Dashboard
    assert_eq!(sys.view, SystemView::Dashboard);
    assert!(sys.handle_escape(&mut wifi)); // Dashboard -> close popup
}
