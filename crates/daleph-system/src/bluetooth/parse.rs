use std::collections::HashMap;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

use super::types::{BluetoothDevice, BluetoothStatus};

pub(super) type ManagedObjects =
    HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

type PropMap = HashMap<String, OwnedValue>;
type IfaceMap = HashMap<String, PropMap>;

fn get_bool(props: &PropMap, key: &str) -> bool {
    props
        .get(key)
        .and_then(|v| bool::try_from(v).ok())
        .unwrap_or(false)
}

fn get_str(props: &PropMap, key: &str) -> Option<String> {
    props
        .get(key)
        .and_then(|v| <&str>::try_from(v).ok())
        .map(str::to_string)
        .filter(|s| !s.is_empty())
}

fn get_u8(props: &PropMap, key: &str) -> Option<u8> {
    props.get(key).and_then(|v| u8::try_from(v).ok())
}

fn get_i16(props: &PropMap, key: &str) -> Option<i16> {
    props.get(key).and_then(|v| i16::try_from(v).ok())
}

fn apply_adapter(status: &mut BluetoothStatus, path: &str, adapter: &PropMap) {
    if status.available {
        return;
    }
    status.available = true;
    status.adapter_path = Some(path.to_string());
    status.powered = get_bool(adapter, "Powered");
    status.discovering = get_bool(adapter, "Discovering");
}

fn has_real_name(dev: &PropMap, address: &str) -> bool {
    get_str(dev, "Name").is_some()
        || get_str(dev, "Alias").is_some_and(|a| a.replace('-', ":") != address)
}

fn parse_device(path: String, ifaces: &IfaceMap) -> Option<BluetoothDevice> {
    let dev = ifaces.get("org.bluez.Device1")?;
    let address = get_str(dev, "Address")?;
    let paired = get_bool(dev, "Paired");
    let connected = get_bool(dev, "Connected");
    if !paired && !connected && !has_real_name(dev, &address) {
        return None;
    }
    let name = get_str(dev, "Alias")
        .or_else(|| get_str(dev, "Name"))
        .unwrap_or_else(|| address.clone());
    Some(BluetoothDevice {
        path,
        address,
        name,
        icon: get_str(dev, "Icon"),
        paired,
        trusted: get_bool(dev, "Trusted"),
        connected,
        battery: ifaces
            .get("org.bluez.Battery1")
            .and_then(|b| get_u8(b, "Percentage")),
        rssi: get_i16(dev, "RSSI"),
    })
}

fn sort_devices(devices: &mut [BluetoothDevice]) {
    devices.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then_with(|| b.paired.cmp(&a.paired))
            .then_with(|| b.rssi.cmp(&a.rssi))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

pub(super) fn parse_managed_objects(objects: ManagedObjects) -> BluetoothStatus {
    let mut status = BluetoothStatus::default();
    let mut devices = Vec::new();

    for (path, ifaces) in objects {
        let path_str = path.as_str().to_string();
        if let Some(adapter) = ifaces.get("org.bluez.Adapter1") {
            apply_adapter(&mut status, &path_str, adapter);
        }
        if let Some(device) = parse_device(path_str, &ifaces) {
            devices.push(device);
        }
    }

    sort_devices(&mut devices);
    status.devices = devices;
    status
}
