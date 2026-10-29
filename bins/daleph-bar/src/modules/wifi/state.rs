use super::messages::WifiFeedback;
use daleph_wifi::{AccessPoint, ConnectRequest, SavedNetwork, WifiEvent, WifiSnapshot, WifiStatus};

#[derive(Debug, Clone)]
pub struct ConnectForm {
    pub req: ConnectRequest,
    pub editable_ssid: bool,
    pub scanned_bssid: Option<String>,
    pub pin_bssid: bool,
    pub show_password: bool,
    pub show_advanced: bool,
}

impl ConnectForm {
    pub fn for_ap(ap: &AccessPoint) -> Self {
        let mut req = ConnectRequest::for_access_point(ap);
        req.bssid = None;
        Self {
            req,
            editable_ssid: false,
            scanned_bssid: (!ap.bssid.is_empty()).then(|| ap.bssid.clone()),
            pin_bssid: false,
            show_password: false,
            show_advanced: false,
        }
    }

    pub fn for_hidden() -> Self {
        Self {
            req: ConnectRequest::for_hidden(),
            editable_ssid: true,
            scanned_bssid: None,
            pin_bssid: false,
            show_password: false,
            show_advanced: false,
        }
    }

    pub fn to_request(&self) -> ConnectRequest {
        let mut req = self.req.clone();
        if !self.pin_bssid {
            req.bssid = None;
        }
        req
    }
}

#[derive(Debug, Clone, Default)]
pub enum WifiView {
    #[default]
    Networks,
    Connect(Box<ConnectForm>),
    Details,
    Saved,
}

#[derive(Debug, Default)]
pub struct WifiState {
    pub status: WifiStatus,
    pub networks: Vec<AccessPoint>,
    pub saved: Vec<SavedNetwork>,
    pub scanning: bool,
    pub busy: Option<String>,
    pub feedback: Option<WifiFeedback>,
    pub view: WifiView,
}

impl WifiState {
    pub fn apply_event(&mut self, event: WifiEvent) {
        match event {
            WifiEvent::Status(status) => {
                if status.active.is_none() && matches!(self.view, WifiView::Details) {
                    self.view = WifiView::Networks;
                }
                self.status = status;
            }
        }
    }

    pub fn apply_snapshot(&mut self, snapshot: WifiSnapshot) {
        self.scanning = false;
        if snapshot.status.active.is_none() && matches!(self.view, WifiView::Details) {
            self.view = WifiView::Networks;
        }
        self.status = snapshot.status;
        self.networks = snapshot.networks;
        self.saved = snapshot.saved;
    }

    pub fn handle_escape(&mut self) -> bool {
        if matches!(self.view, WifiView::Networks) {
            true
        } else {
            self.view = WifiView::Networks;
            false
        }
    }

    pub fn reset_for_open(&mut self) {
        self.view = WifiView::Networks;
        self.feedback = None;
    }

    pub fn clear_transient(&mut self) {
        self.networks.clear();
        self.networks.shrink_to_fit();
        self.saved.clear();
        self.saved.shrink_to_fit();
        self.feedback = None;
        self.view = WifiView::Networks;
        self.scanning = false;
    }
}
