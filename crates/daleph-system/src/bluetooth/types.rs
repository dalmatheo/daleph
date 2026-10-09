#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothDevice {
    pub path: String,
    pub address: String,
    pub name: String,
    pub icon: Option<String>,
    pub paired: bool,
    pub trusted: bool,
    pub connected: bool,
    pub battery: Option<u8>,
    pub rssi: Option<i16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BluetoothStatus {
    pub available: bool,
    pub powered: bool,
    pub discovering: bool,
    pub adapter_path: Option<String>,
    pub devices: Vec<BluetoothDevice>,
}

impl BluetoothStatus {
    pub fn connected_count(&self) -> usize {
        self.devices.iter().filter(|d| d.connected).count()
    }

    pub fn first_connected_name(&self) -> Option<&str> {
        self.devices
            .iter()
            .find(|d| d.connected)
            .map(|d| d.name.as_str())
    }
}
