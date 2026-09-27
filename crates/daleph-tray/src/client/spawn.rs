use super::convert::{build_item, convert};
use super::handle::Tray;
use super::menu::entries;
use super::types::{ItemUpdate, TrackedItem, TrayEvent};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use system_tray::client::{Client, Event};
use system_tray::item::StatusNotifierItem;
use system_tray::menu::TrayMenu;
use tokio::sync::{broadcast, mpsc};

const RETRY_BACKOFF: Duration = Duration::from_secs(2);

pub fn spawn() -> mpsc::UnboundedReceiver<TrayEvent> {
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(run_host_loop(tx));
    rx
}

async fn run_host_loop(tx: mpsc::UnboundedSender<TrayEvent>) {
    let mut tracked: HashMap<String, TrackedItem> = HashMap::new();

    loop {
        if tx.is_closed() {
            return;
        }
        let Some(client) = connect_client().await else {
            tokio::time::sleep(RETRY_BACKOFF).await;
            continue;
        };
        if !run_connected_session(client, &tx, &mut tracked).await {
            return;
        }
        if !clear_tracked(&tx, &mut tracked) {
            return;
        }
        tokio::time::sleep(RETRY_BACKOFF).await;
    }
}

async fn connect_client() -> Option<Arc<Client>> {
    match Client::new().await {
        Ok(client) => Some(Arc::new(client)),
        Err(err) => {
            eprintln!(
                "daleph-tray: could not start the tray host ({err}), retrying in {RETRY_BACKOFF:?}"
            );
            None
        }
    }
}

async fn run_connected_session(
    client: Arc<Client>,
    tx: &mpsc::UnboundedSender<TrayEvent>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> bool {
    let mut events = client.subscribe();

    if tx
        .send(TrayEvent::Connected(Tray::new(client.clone())))
        .is_err()
    {
        return false;
    }
    if !sync_snapshot(&client, tx, tracked) {
        return false;
    }

    poll_session_events(&client, &mut events, tx, tracked).await
}

async fn poll_session_events(
    client: &Client,
    events: &mut broadcast::Receiver<Event>,
    tx: &mpsc::UnboundedSender<TrayEvent>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> bool {
    loop {
        tokio::select! {
            biased;
            () = tx.closed() => return false,
            () = client.closed() => {
                eprintln!(
                    "daleph-tray: session D-Bus disconnected, reconnecting in {RETRY_BACKOFF:?}"
                );
                return true;
            }
            recv = events.recv() => {
                if let Some(reconnect) = handle_broadcast_recv(client, recv, tx, tracked) {
                    return reconnect;
                }
            }
        }
    }
}

fn handle_broadcast_recv(
    client: &Client,
    recv: Result<Event, broadcast::error::RecvError>,
    tx: &mpsc::UnboundedSender<TrayEvent>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> Option<bool> {
    match recv {
        Ok(event) => {
            for event in convert(client, event, tracked) {
                if tx.send(event).is_err() {
                    return Some(false); // the bar is gone
                }
            }
            None
        }
        Err(broadcast::error::RecvError::Lagged(_)) => {
            (!sync_snapshot(client, tx, tracked)).then_some(false)
        }
        Err(broadcast::error::RecvError::Closed) => Some(true),
    }
}

fn clear_tracked(
    tx: &mpsc::UnboundedSender<TrayEvent>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> bool {
    for address in tracked.drain().map(|(addr, _)| addr).collect::<Vec<_>>() {
        if tx.send(TrayEvent::Removed(address)).is_err() {
            return false;
        }
    }
    true
}

fn sync_snapshot(
    client: &Client,
    tx: &mpsc::UnboundedSender<TrayEvent>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> bool {
    let snapshot = snapshot_client_items(client);
    let current: HashSet<String> = snapshot
        .iter()
        .map(|(address, _, _)| address.clone())
        .collect();
    if !remove_stale_items(&current, tx, tracked) {
        return false;
    }
    for (address, sni, menu) in snapshot {
        if !emit_snapshot_item(address, &sni, menu, tx, tracked) {
            return false;
        }
    }
    true
}

fn snapshot_client_items(client: &Client) -> Vec<(String, StatusNotifierItem, Option<TrayMenu>)> {
    let items = client.items();
    let guard = items
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard
        .iter()
        .map(|(address, (item, menu))| (address.clone(), item.clone(), menu.clone()))
        .collect()
}

fn remove_stale_items(
    current: &HashSet<String>,
    tx: &mpsc::UnboundedSender<TrayEvent>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> bool {
    let stale: Vec<String> = tracked
        .keys()
        .filter(|addr| !current.contains(*addr))
        .cloned()
        .collect();
    for address in stale {
        tracked.remove(&address);
        if tx.send(TrayEvent::Removed(address)).is_err() {
            return false;
        }
    }
    true
}

fn emit_snapshot_item(
    address: String,
    sni: &StatusNotifierItem,
    menu: Option<TrayMenu>,
    tx: &mpsc::UnboundedSender<TrayEvent>,
    tracked: &mut HashMap<String, TrackedItem>,
) -> bool {
    let built = build_item(address.clone(), sni);
    let menu_entries = menu.map(|m| entries(&m.submenus)).unwrap_or_default();
    let entry = TrackedItem::from_item(sni.icon_theme_path.clone(), &built, menu_entries.clone());
    tracked.insert(address.clone(), entry);

    if tx.send(TrayEvent::Added(built)).is_err() {
        return false;
    }
    if !menu_entries.is_empty() {
        let update = ItemUpdate::Menu(menu_entries);
        if tx.send(TrayEvent::Updated { address, update }).is_err() {
            return false;
        }
    }
    true
}
