use super::exec::{run_blocking, run_nmcli, WifiError};

pub async fn set_enabled(enabled: bool) -> Result<(), WifiError> {
    run_blocking(move || {
        run_nmcli(&["radio", "wifi", if enabled { "on" } else { "off" }]).map(|_| ())
    })
    .await
}

pub async fn connect_saved(profile: String) -> Result<(), WifiError> {
    run_blocking(move || run_nmcli(&["connection", "up", &profile]).map(|_| ())).await
}

pub async fn disconnect(device: String) -> Result<(), WifiError> {
    run_blocking(move || run_nmcli(&["device", "disconnect", &device]).map(|_| ())).await
}

pub async fn forget(profile: String) -> Result<(), WifiError> {
    run_blocking(move || run_nmcli(&["connection", "delete", &profile]).map(|_| ())).await
}

pub async fn set_autoconnect(uuid: String, autoconnect: bool) -> Result<(), WifiError> {
    run_blocking(move || {
        run_nmcli(&[
            "connection",
            "modify",
            &uuid,
            "connection.autoconnect",
            if autoconnect { "yes" } else { "no" },
        ])
        .map(|_| ())
    })
    .await
}
