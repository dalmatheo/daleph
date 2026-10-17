use zbus::Proxy;

use super::{set_default_timeout_ms, DALEPH_IFACE, FDO_BUS, FDO_PATH};

async fn call_control<B>(method: &str, body: &B) -> Result<(), String>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let conn = crate::session_bus().await?;
    let proxy = Proxy::new(&conn, FDO_BUS, FDO_PATH, DALEPH_IFACE)
        .await
        .map_err(|e| e.to_string())?;
    proxy
        .call::<_, _, ()>(method, body)
        .await
        .map_err(|e| e.to_string())
}

pub async fn set_default_timeout(timeout_ms: u32) -> Result<(), String> {
    set_default_timeout_ms(timeout_ms);
    call_control("SetDefaultTimeout", &(timeout_ms,)).await
}

pub async fn set_dnd(enabled: bool) -> Result<(), String> {
    call_control("SetDnd", &(enabled,)).await
}

pub async fn dismiss_toast(id: u32) -> Result<(), String> {
    call_control("DismissToast", &(id,)).await
}

pub async fn dismiss(id: u32) -> Result<(), String> {
    call_control("Dismiss", &(id,)).await
}

pub async fn dismiss_all() -> Result<(), String> {
    call_control("DismissAll", &()).await
}

pub async fn mark_all_read() -> Result<(), String> {
    call_control("MarkAllRead", &()).await
}

pub async fn invoke_action(id: u32, action_key: String) -> Result<(), String> {
    call_control("InvokeAction", &(id, action_key)).await
}
