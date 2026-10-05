use crate::nm::status_snapshot;
use crate::types::{WifiEvent, WifiStatus};
use futures_lite::StreamExt;
use std::time::Duration;
use tokio::sync::mpsc;
use zbus::fdo::DBusProxy;
use zbus::{Connection, MatchRule, Message, MessageStream};

const RETRY_BACKOFF: Duration = Duration::from_secs(5);
const DEBOUNCE: Duration = Duration::from_millis(350);

pub fn watch() -> mpsc::UnboundedReceiver<WifiEvent> {
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(run_watch_loop(tx));
    rx
}

async fn run_watch_loop(tx: mpsc::UnboundedSender<WifiEvent>) {
    let mut last = status_snapshot().await;
    if tx.send(WifiEvent::Status(last.clone())).is_err() {
        return;
    }

    loop {
        if tx.is_closed() {
            return;
        }
        if let Some(conn) = subscribe_nm_signals().await {
            if !stream_nm_signals(&conn, &tx, &mut last).await {
                return;
            }
        }
        tokio::time::sleep(RETRY_BACKOFF).await;
    }
}

async fn subscribe_nm_signals() -> Option<Connection> {
    let conn = Connection::system().await.ok()?;
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.NetworkManager")
        .ok()?
        .build();
    let dbus = DBusProxy::new(&conn).await.ok()?;
    dbus.add_match_rule(rule).await.ok()?;
    Some(conn)
}

async fn stream_nm_signals(
    conn: &Connection,
    tx: &mpsc::UnboundedSender<WifiEvent>,
    last: &mut WifiStatus,
) -> bool {
    let mut stream = MessageStream::from(conn);
    while let Some(msg) = stream.next().await {
        if tx.is_closed() {
            return false;
        }
        let Ok(msg) = msg else { continue };
        if !is_relevant_signal(&msg) {
            continue;
        }
        debounce_signals(&mut stream, DEBOUNCE).await;

        let fresh = status_snapshot().await;
        if fresh != *last {
            *last = fresh.clone();
            if tx.send(WifiEvent::Status(fresh)).is_err() {
                return false;
            }
        }
    }
    true
}

fn is_relevant_signal(msg: &Message) -> bool {
    let header = msg.header();
    if header.message_type() != zbus::message::Type::Signal {
        return false;
    }
    let Some(path) = header.path().map(|p| p.as_str()) else {
        return true;
    };
    !(path.contains("/AccessPoint/")
        || path.contains("/DHCP")
        || path.contains("/IP4Config/")
        || path.contains("/IP6Config/"))
}

async fn debounce_signals(stream: &mut MessageStream, duration: Duration) {
    let deadline = tokio::time::Instant::now() + duration;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, stream.next()).await {
            Ok(Some(_)) => continue,
            _ => break,
        }
    }
}

const _: fn(&WifiStatus, &WifiStatus) -> bool = PartialEq::eq;
