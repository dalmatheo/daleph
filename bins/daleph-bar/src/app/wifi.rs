use super::state::{App, Popup, PopupContent};
use super::Message;
use crate::modules::system::SystemView;
use crate::modules::wifi::{ConnectForm, WifiFeedback, WifiMessage, WifiView};
use iced::Task;
use std::future::Future;

impl App {
    pub(super) fn handle_wifi(&mut self, message: WifiMessage) -> Task<Message> {
        match message {
            WifiMessage::ClosePopup => self.close_popup(),
            WifiMessage::Event(event) => self.handle_wifi_event(event),
            WifiMessage::Snapshot(snap) => {
                self.wifi.apply_snapshot(snap);
                Task::none()
            }
            WifiMessage::ShowNetworks => self.set_wifi_view(WifiView::Networks),
            WifiMessage::ShowDetails => {
                if self.wifi.status.active.is_some() {
                    self.wifi.view = WifiView::Details;
                }
                Task::none()
            }
            WifiMessage::ShowSaved => self.set_wifi_view(WifiView::Saved),
            WifiMessage::OpenConnectForm(ap) => self.open_wifi_form(ConnectForm::for_ap(&ap)),
            WifiMessage::OpenHiddenForm => self.open_wifi_form(ConnectForm::for_hidden()),
            WifiMessage::ActionDone(result) => self.handle_wifi_action_done(result),
            WifiMessage::DismissFeedback => {
                self.wifi.feedback = None;
                Task::none()
            }
            other => self.handle_wifi_action(other),
        }
    }

    fn handle_wifi_action(&mut self, message: WifiMessage) -> Task<Message> {
        match message {
            WifiMessage::ToggleRadio => self.handle_wifi_toggle_radio(),
            WifiMessage::Rescan => self.handle_wifi_rescan(),
            WifiMessage::ConnectSaved(profile) => self.handle_wifi_connect_saved(profile),
            WifiMessage::Disconnect => self.handle_wifi_disconnect(),
            WifiMessage::Forget(profile) => self.handle_wifi_forget(profile),
            WifiMessage::ToggleAutoconnect(uuid, auto) => self.handle_wifi_autoconnect(uuid, auto),
            WifiMessage::SubmitConnect => self.handle_wifi_submit_connect(),
            field_msg => {
                if let WifiView::Connect(form) = &mut self.wifi.view {
                    apply_connect_form_field(form, field_msg);
                }
                Task::none()
            }
        }
    }

    fn set_wifi_view(&mut self, view: WifiView) -> Task<Message> {
        self.wifi.view = view;
        Task::none()
    }

    fn open_wifi_form(&mut self, form: ConnectForm) -> Task<Message> {
        self.wifi.feedback = None;
        self.wifi.view = WifiView::Connect(Box::new(form));
        Task::none()
    }

    fn handle_wifi_event(&mut self, event: daleph_wifi::WifiEvent) -> Task<Message> {
        self.wifi.apply_event(event);
        let is_wifi_open = matches!(
            &self.popup,
            Some(Popup {
                content: PopupContent::System,
                ..
            })
        ) && self.system.view == SystemView::Wifi;
        if is_wifi_open && !self.wifi.scanning {
            return scan_wifi_task(false);
        }
        Task::none()
    }

    fn handle_wifi_toggle_radio(&mut self) -> Task<Message> {
        let target = !self.wifi.status.enabled;
        let busy = if target {
            "Enabling Wi-Fi…"
        } else {
            "Disabling Wi-Fi…"
        };
        let done = if target {
            "Wi-Fi enabled"
        } else {
            "Wi-Fi disabled"
        };
        self.wifi_action(Some(busy.into()), async move {
            daleph_wifi::set_enabled(target)
                .await
                .map(|()| done.into())
                .map_err(|e| e.to_string())
        })
    }

    fn handle_wifi_rescan(&mut self) -> Task<Message> {
        self.wifi.scanning = true;
        self.wifi.feedback = None;
        scan_wifi_task(true)
    }

    fn handle_wifi_connect_saved(&mut self, profile: String) -> Task<Message> {
        let label = profile.clone();
        self.wifi_action(Some(format!("Connecting to {profile}…")), async move {
            daleph_wifi::connect_saved(profile)
                .await
                .map(|()| format!("Connected to {label}"))
                .map_err(|e| e.to_string())
        })
    }

    fn handle_wifi_disconnect(&mut self) -> Task<Message> {
        let Some(device) = self.wifi.status.device.clone() else {
            return Task::none();
        };
        self.wifi_action(Some("Disconnecting…".into()), async move {
            daleph_wifi::disconnect(device)
                .await
                .map(|()| "Disconnected".into())
                .map_err(|e| e.to_string())
        })
    }

    fn handle_wifi_forget(&mut self, profile: String) -> Task<Message> {
        self.wifi_action(Some(format!("Forgetting {profile}…")), async move {
            daleph_wifi::forget(profile)
                .await
                .map(|()| "Network forgotten".into())
                .map_err(|e| e.to_string())
        })
    }

    fn handle_wifi_autoconnect(&mut self, uuid: String, auto: bool) -> Task<Message> {
        let done = if auto {
            "Auto-connect enabled"
        } else {
            "Auto-connect disabled"
        };
        self.wifi_action(None, async move {
            daleph_wifi::set_autoconnect(uuid, auto)
                .await
                .map(|()| done.into())
                .map_err(|e| e.to_string())
        })
    }

    fn handle_wifi_submit_connect(&mut self) -> Task<Message> {
        let WifiView::Connect(form) = &self.wifi.view else {
            return Task::none();
        };
        let req = form.to_request();
        let ssid = req.ssid.trim().to_string();
        self.wifi_action(Some(format!("Connecting to {ssid}…")), async move {
            daleph_wifi::connect(req)
                .await
                .map(|()| format!("Connected to {ssid}"))
                .map_err(|e| e.to_string())
        })
    }

    fn handle_wifi_action_done(&mut self, result: Result<String, String>) -> Task<Message> {
        self.wifi.busy = None;
        match result {
            Ok(info) => {
                self.wifi.feedback = Some(WifiFeedback::Info(info));
                if matches!(self.wifi.view, WifiView::Connect(_) | WifiView::Details) {
                    self.wifi.view = WifiView::Networks;
                }
            }
            Err(err) => self.wifi.feedback = Some(WifiFeedback::Error(err)),
        }
        scan_wifi_task(false)
    }

    fn wifi_action<F>(&mut self, busy: Option<String>, fut: F) -> Task<Message>
    where
        F: Future<Output = Result<String, String>> + Send + 'static,
    {
        if let Some(label) = busy {
            self.wifi.busy = Some(label);
            self.wifi.feedback = None;
        }
        Task::perform(fut, |res| Message::Wifi(WifiMessage::ActionDone(res)))
    }
}

fn scan_wifi_task(rescan: bool) -> Task<Message> {
    Task::perform(daleph_wifi::scan_snapshot(rescan), |snap| {
        Message::Wifi(WifiMessage::Snapshot(snap))
    })
}

fn apply_connect_form_field(form: &mut ConnectForm, msg: WifiMessage) {
    match msg {
        WifiMessage::FormSsid(s) => form.req.ssid = s,
        WifiMessage::FormSecurity(sec) => form.req.security = sec,
        WifiMessage::FormPassword(pw) => form.req.password = pw,
        WifiMessage::FormToggleShowPassword => form.show_password = !form.show_password,
        WifiMessage::FormEapMethod(m) => form.req.eap_method = m,
        WifiMessage::FormPhase2Auth(p2) => form.req.phase2_auth = p2,
        WifiMessage::FormIdentity(id) => form.req.identity = id,
        WifiMessage::FormAnonymousIdentity(a) => form.req.anonymous_identity = a,
        WifiMessage::FormCaCert(c) => form.req.ca_cert = c,
        WifiMessage::FormToggleAdvanced => form.show_advanced = !form.show_advanced,
        other => apply_connect_form_advanced(form, other),
    }
}

fn apply_connect_form_advanced(form: &mut ConnectForm, msg: WifiMessage) {
    match msg {
        WifiMessage::FormToggleHidden => form.req.hidden = !form.req.hidden,
        WifiMessage::FormToggleAutoconnect => form.req.autoconnect = !form.req.autoconnect,
        WifiMessage::FormBand(b) => form.req.band = b,
        WifiMessage::FormMacMode(m) => form.req.mac_mode = m,
        WifiMessage::FormTogglePinBssid => {
            form.pin_bssid = !form.pin_bssid;
            if form.pin_bssid && form.req.bssid.is_none() {
                form.req.bssid = form.scanned_bssid.clone();
            }
        }
        WifiMessage::FormBssid(b) => form.req.bssid = Some(b),
        WifiMessage::FormToggleMetered => form.req.metered = !form.req.metered,
        WifiMessage::FormIpMethod(m) => form.req.ip_method = m,
        WifiMessage::FormStaticIp(ip) => form.req.static_ip = ip,
        WifiMessage::FormGateway(gw) => form.req.gateway = gw,
        WifiMessage::FormDns(dns) => form.req.dns = dns,
        _ => {}
    }
}
