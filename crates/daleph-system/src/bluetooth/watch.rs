use futures_lite::StreamExt;
use std::time::Duration;
use tokio::sync::mpsc;
use zbus::fdo::DBusProxy;
use zbus::{Connection, MatchRule, MessageStream, Proxy};

use super::parse::{parse_managed_objects, ManagedObjects};
use super::types::BluetoothStatus;

const RETRY: Duration = Duration::from_secs(5);
const DEBOUNCE: Duration = Duration::from_millis(250);

async fn query_on(conn: &Connection) -> BluetoothStatus {
    let Ok(proxy) = Proxy::new(conn, "org.bluez", "/", "org.freedesktop.DBus.ObjectManager").await
    else {
        return BluetoothStatus::default();
    };
    let Ok(objects) = proxy
        .call::<_, _, ManagedObjects>("GetManagedObjects", &())
        .await
    else {
        return BluetoothStatus::default();
    };
    parse_managed_objects(objects)
}

pub async fn snapshot() -> BluetoothStatus {
    let Ok(conn) = crate::system_bus().await else {
        return BluetoothStatus::default();
    };
    query_on(&conn).await
}

async fn subscribe_bluez_signals(conn: &Connection) -> Option<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.bluez")
        .ok()?
        .build();
    let dbus = DBusProxy::new(conn).await.ok()?;
    dbus.add_match_rule(rule).await.ok()?;
    Some(MessageStream::from(conn))
}

async fn debounce_signals(stream: &mut MessageStream) {
    let deadline = tokio::time::Instant::now() + DEBOUNCE;
    loop {
        let rem = deadline.saturating_duration_since(tokio::time::Instant::now());
        if rem.is_zero() {
            break;
        }
        match tokio::time::timeout(rem, stream.next()).await {
            Ok(Some(_)) => continue,
            _ => break,
        }
    }
}

async fn emit_if_changed(
    conn: &Connection,
    tx: &mpsc::UnboundedSender<BluetoothStatus>,
    last: &mut BluetoothStatus,
) -> bool {
    let fresh = query_on(conn).await;
    if fresh == *last {
        return true;
    }
    *last = fresh.clone();
    tx.send(fresh).is_ok()
}

async fn drain_signal_stream(
    conn: &Connection,
    stream: &mut MessageStream,
    tx: &mpsc::UnboundedSender<BluetoothStatus>,
    last: &mut BluetoothStatus,
) -> bool {
    loop {
        tokio::select! {
            biased;
            () = tx.closed() => return false,
            next_msg = stream.next() => {
                let Some(msg) = next_msg else {
                    return true;
                };
                let Ok(msg) = msg else { continue };
                if msg.header().message_type() != zbus::message::Type::Signal {
                    continue;
                }
                debounce_signals(stream).await;
                if !emit_if_changed(conn, tx, last).await {
                    return false;
                }
            }
        }
    }
}

async fn watch_loop(tx: mpsc::UnboundedSender<BluetoothStatus>) {
    let mut last = snapshot().await;
    if tx.send(last.clone()).is_err() {
        return;
    }

    loop {
        if tx.is_closed() {
            return;
        }
        let Ok(conn) = Connection::system().await else {
            tokio::time::sleep(RETRY).await;
            continue;
        };
        if let Some(mut stream) = subscribe_bluez_signals(&conn).await {
            let keep_going = drain_signal_stream(&conn, &mut stream, &tx, &mut last).await;
            drop(stream);
            let _ = conn.close().await;
            if !keep_going {
                return;
            }
        } else {
            let _ = conn.close().await;
        }
        tokio::time::sleep(RETRY).await;
    }
}

pub fn watch() -> mpsc::UnboundedReceiver<BluetoothStatus> {
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(watch_loop(tx));
    rx
}
