use futures_lite::StreamExt;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use zbus::fdo::DBusProxy;
use zbus::{Connection, MatchRule, Message, MessageStream, Proxy};

use super::dbus::{DalephControlIface, FdoNotificationsIface};
use super::media::cleanup_stale_media_dir;
use super::state::SharedState;
use super::types::NotificationsStatus;
use super::{DALEPH_IFACE, FDO_BUS, FDO_PATH};

const RECONNECT_DELAY: Duration = Duration::from_secs(3);
const CONFLICT_RETRY: Duration = Duration::from_secs(5);

enum HostOutcome {
    Exit,
    Reconnect,
}

pub fn watch(is_primary: bool) -> mpsc::UnboundedReceiver<NotificationsStatus> {
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        if is_primary {
            cleanup_stale_media_dir();
            run_primary_daemon(tx).await;
        } else {
            run_secondary_watcher(tx).await;
        }
    });
    rx
}

async fn serve_interfaces(conn: &Connection, shared: &Arc<SharedState>) -> bool {
    let server = conn.object_server();
    let fdo_ok = server
        .at(
            FDO_PATH,
            FdoNotificationsIface {
                state: Arc::downgrade(shared),
            },
        )
        .await
        .is_ok();
    let ctrl_ok = server
        .at(
            FDO_PATH,
            DalephControlIface {
                state: Arc::downgrade(shared),
            },
        )
        .await
        .is_ok();
    fdo_ok && ctrl_ok
}

async fn wait_while_hosting(
    conn: &Connection,
    tx: &mpsc::UnboundedSender<NotificationsStatus>,
) -> HostOutcome {
    tokio::select! {
        biased;
        () = tx.closed() => HostOutcome::Exit,
        () = conn.closed() => HostOutcome::Reconnect,
    }
}

async fn wait_on_name_conflict(
    conn: &Connection,
    tx: &mpsc::UnboundedSender<NotificationsStatus>,
    warned_conflict: &mut bool,
) -> Option<HostOutcome> {
    if !*warned_conflict {
        eprintln!(
            "daleph-bar: another daemon currently owns {FDO_BUS} (stop mako/dunst to use Daleph's built-in notifications)"
        );
        *warned_conflict = true;
    }
    if tx.send(NotificationsStatus::default()).is_err() {
        return Some(HostOutcome::Exit);
    }
    tokio::select! {
        biased;
        () = tx.closed() => Some(HostOutcome::Exit),
        () = conn.closed() => Some(HostOutcome::Reconnect),
        () = tokio::time::sleep(CONFLICT_RETRY) => None,
    }
}

async fn host_fdo_name(
    conn: &Connection,
    shared: &Arc<SharedState>,
    tx: &mpsc::UnboundedSender<NotificationsStatus>,
    warned_conflict: &mut bool,
) -> HostOutcome {
    loop {
        match conn.request_name(FDO_BUS).await {
            Ok(()) => {
                *warned_conflict = false;
                shared.broadcast().await;
                return wait_while_hosting(conn, tx).await;
            }
            Err(zbus::Error::NameTaken) => {
                if let Some(outcome) = wait_on_name_conflict(conn, tx, warned_conflict).await {
                    return outcome;
                }
            }
            Err(_) => return HostOutcome::Reconnect,
        }
    }
}

async fn run_primary_daemon(tx: mpsc::UnboundedSender<NotificationsStatus>) {
    let mut warned_conflict = false;
    loop {
        if tx.is_closed() {
            return;
        }
        let Ok(conn) = Connection::session().await else {
            tokio::time::sleep(RECONNECT_DELAY).await;
            continue;
        };

        let shared = SharedState::new(conn.clone(), tx.clone());
        let outcome = if serve_interfaces(&conn, &shared).await {
            host_fdo_name(&conn, &shared, &tx, &mut warned_conflict).await
        } else {
            HostOutcome::Reconnect
        };

        drop(shared);
        let _ = conn.close().await;
        if matches!(outcome, HostOutcome::Exit) {
            return;
        }
        tokio::time::sleep(RECONNECT_DELAY).await;
    }
}

async fn fetch_initial_secondary_state(
    conn: &Connection,
    tx: &mpsc::UnboundedSender<NotificationsStatus>,
) -> bool {
    let Ok(proxy) = Proxy::new(conn, FDO_BUS, FDO_PATH, DALEPH_IFACE).await else {
        return true;
    };
    let Ok(json) = proxy.call::<_, _, String>("GetState", &()).await else {
        return true;
    };
    let Ok(mut snap) = serde_json::from_str::<NotificationsStatus>(&json) else {
        return true;
    };
    snap.is_primary_host = false;
    tx.send(snap).is_ok()
}

async fn subscribe_state_changes(conn: &Connection) -> Option<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(DALEPH_IFACE)
        .ok()?
        .member("StateChanged")
        .ok()?
        .build();
    let dbus = DBusProxy::new(conn).await.ok()?;
    dbus.add_match_rule(rule).await.ok()?;
    Some(MessageStream::from(conn))
}

fn forward_state_signal(msg: &Message, tx: &mpsc::UnboundedSender<NotificationsStatus>) -> bool {
    let Ok(json) = msg.body().deserialize::<String>() else {
        return true;
    };
    let Ok(mut snap) = serde_json::from_str::<NotificationsStatus>(&json) else {
        return true;
    };
    snap.is_primary_host = false;
    tx.send(snap).is_ok()
}

async fn drain_secondary_stream(
    stream: &mut MessageStream,
    tx: &mpsc::UnboundedSender<NotificationsStatus>,
) -> HostOutcome {
    loop {
        tokio::select! {
            biased;
            () = tx.closed() => return HostOutcome::Exit,
            next_msg = stream.next() => {
                let Some(msg) = next_msg else {
                    return HostOutcome::Reconnect;
                };
                if let Ok(msg) = msg {
                    if !forward_state_signal(&msg, tx) {
                        return HostOutcome::Exit;
                    }
                }
            }
        }
    }
}

async fn run_secondary_watcher(tx: mpsc::UnboundedSender<NotificationsStatus>) {
    loop {
        if tx.is_closed() {
            return;
        }
        let Ok(conn) = Connection::session().await else {
            tokio::time::sleep(RECONNECT_DELAY).await;
            continue;
        };

        let outcome = if !fetch_initial_secondary_state(&conn, &tx).await {
            HostOutcome::Exit
        } else if let Some(mut stream) = subscribe_state_changes(&conn).await {
            let res = drain_secondary_stream(&mut stream, &tx).await;
            drop(stream);
            res
        } else {
            HostOutcome::Reconnect
        };

        let _ = conn.close().await;
        if matches!(outcome, HostOutcome::Exit) {
            return;
        }
        tokio::time::sleep(RECONNECT_DELAY).await;
    }
}
