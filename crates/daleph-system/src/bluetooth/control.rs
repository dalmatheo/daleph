use zbus::zvariant::{OwnedObjectPath, Value};
use zbus::Proxy;

async fn set_property(path: &str, iface: &str, prop: &str, value: Value<'_>) -> Result<(), String> {
    let conn = crate::system_bus().await?;
    let proxy = Proxy::new(&conn, "org.bluez", path, "org.freedesktop.DBus.Properties")
        .await
        .map_err(|e| e.to_string())?;
    proxy
        .call::<_, _, ()>("Set", &(iface, prop, value))
        .await
        .map_err(|e| clean_dbus_err(&e.to_string()))
}

async fn call_void(path: &str, iface: &str, method: &str) -> Result<(), String> {
    let conn = crate::system_bus().await?;
    let proxy = Proxy::new(&conn, "org.bluez", path, iface)
        .await
        .map_err(|e| e.to_string())?;
    proxy
        .call::<_, _, ()>(method, &())
        .await
        .map_err(|e| clean_dbus_err(&e.to_string()))
}

fn clean_dbus_err(raw: &str) -> String {
    raw.rsplit(':').next().unwrap_or(raw).trim().to_string()
}

pub async fn set_powered(adapter_path: String, powered: bool) -> Result<(), String> {
    set_property(
        &adapter_path,
        "org.bluez.Adapter1",
        "Powered",
        Value::from(powered),
    )
    .await
}

pub async fn set_discovering(adapter_path: String, discover: bool) -> Result<(), String> {
    let method = if discover {
        "StartDiscovery"
    } else {
        "StopDiscovery"
    };
    call_void(&adapter_path, "org.bluez.Adapter1", method).await
}

pub async fn connect(device_path: String) -> Result<(), String> {
    call_void(&device_path, "org.bluez.Device1", "Connect").await
}

pub async fn disconnect(device_path: String) -> Result<(), String> {
    call_void(&device_path, "org.bluez.Device1", "Disconnect").await
}

pub async fn pair_and_connect(device_path: String) -> Result<(), String> {
    if let Err(err) = call_void(&device_path, "org.bluez.Device1", "Pair").await {
        if !err.to_ascii_lowercase().contains("already") {
            return Err(err);
        }
    }
    let _ = set_property(
        &device_path,
        "org.bluez.Device1",
        "Trusted",
        Value::from(true),
    )
    .await;
    call_void(&device_path, "org.bluez.Device1", "Connect").await
}

pub async fn set_trusted(device_path: String, trusted: bool) -> Result<(), String> {
    set_property(
        &device_path,
        "org.bluez.Device1",
        "Trusted",
        Value::from(trusted),
    )
    .await
}

pub async fn remove_device(adapter_path: String, device_path: String) -> Result<(), String> {
    let conn = crate::system_bus().await?;
    let proxy = Proxy::new(
        &conn,
        "org.bluez",
        adapter_path.as_str(),
        "org.bluez.Adapter1",
    )
    .await
    .map_err(|e| e.to_string())?;
    let obj = OwnedObjectPath::try_from(device_path).map_err(|e| e.to_string())?;
    proxy
        .call::<_, _, ()>("RemoveDevice", &(obj,))
        .await
        .map_err(|e| clean_dbus_err(&e.to_string()))
}
