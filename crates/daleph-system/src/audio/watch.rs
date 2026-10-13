use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStdout};
use tokio::sync::mpsc;

use super::types::AudioStatus;
use super::wpctl::snapshot;

const DEBOUNCE: Duration = Duration::from_millis(400);

fn is_relevant_pw_line(line: &str) -> bool {
    line.contains("Audio/Sink")
        || line.contains("Audio/Source")
        || line.contains("Stream/Output/Audio")
        || line.contains("default.audio")
        || line.contains("channelVolumes")
        || line.contains("\"mute\"")
        || line.contains("\"info\": null")
}

fn spawn_pw_monitor() -> Option<(Child, ChildStdout)> {
    let mut child = tokio::process::Command::new("pw-dump")
        .args(["--monitor", "--no-colors"])
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    Some((child, stdout))
}

fn emit_if_changed(
    tx: &mpsc::UnboundedSender<AudioStatus>,
    last_sent: &mut Option<AudioStatus>,
    status: AudioStatus,
) -> bool {
    if last_sent.as_ref() == Some(&status) {
        return true;
    }
    *last_sent = Some(status.clone());
    tx.send(status).is_ok()
}

#[derive(Default)]
struct MonitorState {
    batch_relevant: bool,
    pending_refresh: bool,
    saw_initial_dump: bool,
}

impl MonitorState {
    fn on_line(&mut self, line: &str) -> bool {
        if !self.batch_relevant && is_relevant_pw_line(line) {
            self.batch_relevant = true;
        }
        if line != "]\n" && line != "]" {
            return false;
        }
        let should_arm = self.saw_initial_dump && self.batch_relevant;
        self.saw_initial_dump = true;
        self.batch_relevant = false;
        if should_arm {
            self.pending_refresh = true;
        }
        should_arm
    }
}

async fn monitor_stdout(
    stdout: ChildStdout,
    tx: &mpsc::UnboundedSender<AudioStatus>,
    last_sent: &mut Option<AudioStatus>,
) -> bool {
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let mut state = MonitorState::default();
    let debounce = tokio::time::sleep(Duration::from_secs(3600));
    tokio::pin!(debounce);
    loop {
        line.clear();
        tokio::select! {
            biased;
            () = tx.closed() => return false,
            res = reader.read_line(&mut line) => match res {
                Ok(0) | Err(_) => return true,
                Ok(_) if state.on_line(&line) => arm_debounce(&mut debounce),
                Ok(_) => {}
            },
            () = &mut debounce, if state.pending_refresh => {
                state.pending_refresh = false;
                if !emit_if_changed(tx, last_sent, snapshot().await) { return false; }
            }
        }
    }
}

fn arm_debounce(debounce: &mut std::pin::Pin<&mut tokio::time::Sleep>) {
    debounce
        .as_mut()
        .reset(tokio::time::Instant::now() + DEBOUNCE);
}

async fn watch_loop(tx: mpsc::UnboundedSender<AudioStatus>) {
    let mut last_sent: Option<AudioStatus> = None;

    loop {
        if !emit_if_changed(&tx, &mut last_sent, snapshot().await) {
            return;
        }
        let Some((mut child, stdout)) = spawn_pw_monitor() else {
            tokio::time::sleep(Duration::from_secs(5)).await;
            continue;
        };

        let keep_going = monitor_stdout(stdout, &tx, &mut last_sent).await;
        let _ = child.kill().await;
        if !keep_going || tx.is_closed() {
            return;
        }
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}

pub fn watch() -> mpsc::UnboundedReceiver<AudioStatus> {
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(watch_loop(tx));
    rx
}
