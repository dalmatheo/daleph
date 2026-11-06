use crate::app::state::App;
use crate::app::Message;
use crate::modules::system::SystemMessage;
use daleph_system::bluetooth as bt;
use iced::Task;

impl App {
    pub(super) fn handle_system_bt(&mut self, msg: SystemMessage) -> Task<Message> {
        match msg {
            SystemMessage::BtTogglePower => self.bt_toggle_power(),
            SystemMessage::BtToggleDiscovery => self.bt_toggle_discovery(),
            SystemMessage::BtConnect(p) => self.bt_action(
                Some("Connecting Bluetooth device…"),
                bt::connect(p),
                "Device connected",
            ),
            SystemMessage::BtDisconnect(p) => self.bt_action(
                Some("Disconnecting…"),
                bt::disconnect(p),
                "Device disconnected",
            ),
            SystemMessage::BtPairAndConnect(p) => self.bt_action(
                Some("Pairing & connecting…"),
                bt::pair_and_connect(p),
                "Device paired & connected",
            ),
            SystemMessage::BtToggleTrust(p, t) => self.bt_toggle_trust(p, t),
            SystemMessage::BtRemove(p) => self.bt_remove_device(p),
            _ => Task::none(),
        }
    }

    fn bt_toggle_trust(&mut self, path: String, trusted: bool) -> Task<Message> {
        let done = if trusted {
            "Device trusted"
        } else {
            "Device untrusted"
        };
        self.bt_action(None, bt::set_trusted(path, trusted), done)
    }

    fn bt_action<F>(&mut self, busy: Option<&str>, fut: F, done: &'static str) -> Task<Message>
    where
        F: std::future::Future<Output = Result<(), String>> + Send + 'static,
    {
        self.sys_action(busy, async move { fut.await.map(|()| done.into()) })
    }

    fn bt_toggle_power(&mut self) -> Task<Message> {
        let Some(adapter) = self.system.bluetooth.adapter_path.clone() else {
            return Task::none();
        };
        let target = !self.system.bluetooth.powered;
        let busy = if target {
            "Enabling Bluetooth…"
        } else {
            "Disabling Bluetooth…"
        };
        let done = if target {
            "Bluetooth enabled"
        } else {
            "Bluetooth disabled"
        };
        self.bt_action(Some(busy), bt::set_powered(adapter, target), done)
    }

    fn bt_toggle_discovery(&mut self) -> Task<Message> {
        let Some(adapter) = self.system.bluetooth.adapter_path.clone() else {
            return Task::none();
        };
        let target = !self.system.bluetooth.discovering;
        Task::perform(
            async move {
                let _ = bt::set_discovering(adapter, target).await;
                bt::snapshot().await
            },
            |status| Message::System(SystemMessage::BluetoothEvent(status)),
        )
    }

    fn bt_remove_device(&mut self, path: String) -> Task<Message> {
        let Some(adapter) = self.system.bluetooth.adapter_path.clone() else {
            return Task::none();
        };
        self.bt_action(
            Some("Removing device…"),
            bt::remove_device(adapter, path),
            "Device removed",
        )
    }
}
