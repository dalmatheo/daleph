use crate::event::Event;
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("HYPRLAND_INSTANCE_SIGNATURE is not set; is Hyprland running?")]
    NotRunning,
    #[error("could not determine XDG_RUNTIME_DIR")]
    NoRuntimeDir,
    #[error("failed to connect to {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub fn socket_path() -> Result<PathBuf, ConnectError> {
    let signature =
        std::env::var("HYPRLAND_INSTANCE_SIGNATURE").map_err(|_| ConnectError::NotRunning)?;
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").map_err(|_| ConnectError::NoRuntimeDir)?;
    Ok(PathBuf::from(runtime_dir)
        .join("hypr")
        .join(signature)
        .join(".socket2.sock"))
}

pub async fn connect() -> Result<UnixStream, ConnectError> {
    let path = socket_path()?;
    UnixStream::connect(&path)
        .await
        .map_err(|source| ConnectError::Io { path, source })
}

pub fn is_bar_event(name: &str) -> bool {
    matches!(
        name,
        "workspace"
            | "workspacev2"
            | "createworkspace"
            | "createworkspacev2"
            | "destroyworkspace"
            | "destroyworkspacev2"
            | "focusedmon"
            | "focusedmonv2"
            | "openwindow"
            | "closewindow"
            | "movewindow"
            | "movewindowv2"
            | "moveworkspace"
            | "moveworkspacev2"
            | "monitoradded"
            | "monitoraddedv2"
            | "monitorremoved"
            | "monitorremovedv2"
            | "hyprsplit"
    )
}

pub fn is_monitor_event(name: &str) -> bool {
    matches!(
        name,
        "monitoradded" | "monitoraddedv2" | "monitorremoved" | "monitorremovedv2"
    )
}

pub fn watch() -> mpsc::UnboundedReceiver<Event> {
    watch_filtered(|_| true)
}

pub fn watch_filtered(accept: fn(&str) -> bool) -> mpsc::UnboundedReceiver<Event> {
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(run_watch_loop(tx, accept));
    rx
}

async fn run_watch_loop(tx: mpsc::UnboundedSender<Event>, accept: fn(&str) -> bool) {
    const BACKOFF: Duration = Duration::from_secs(2);

    loop {
        match connect().await {
            Ok(stream) => {
                if let Err(err) = read_events(stream, &tx, accept).await {
                    eprintln!(
                        "daleph-hyprland: connection lost ({err}), reconnecting in {BACKOFF:?}"
                    );
                }
            }
            Err(err) => {
                eprintln!("daleph-hyprland: {err}, retrying in {BACKOFF:?}");
            }
        }

        if tx.is_closed() {
            break;
        }
        tokio::time::sleep(BACKOFF).await;
    }
}

async fn read_events(
    stream: UnixStream,
    tx: &mpsc::UnboundedSender<Event>,
    accept: fn(&str) -> bool,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut line = String::with_capacity(128);

    loop {
        line.clear();
        if reader.read_line(&mut line).await? == 0 {
            break;
        }
        if let Some(event) = parse_accepted_event(&line, accept) {
            if tx.send(event).is_err() {
                break;
            }
        }
    }

    Ok(())
}

fn parse_accepted_event(line: &str, accept: fn(&str) -> bool) -> Option<Event> {
    let trimmed = line.trim();
    let (name, _) = trimmed.split_once(">>")?;
    accept(name).then(|| Event::parse_line(trimmed)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_hyprsplit_as_bar_event() {
        assert!(is_bar_event("hyprsplit"));
    }
}
