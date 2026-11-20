use daleph_launcher_core::LauncherMode;
use std::io::Write;
use std::os::unix::net::UnixStream as StdUnixStream;
use std::path::PathBuf;
use tokio::io::AsyncReadExt;
use tokio::net::UnixListener;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpcCommand {
    Toggle(LauncherMode),
    Quit,
}

pub fn socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    dir.join("daleph-launcher.sock")
}

fn mode_to_str(mode: LauncherMode) -> &'static str {
    match mode {
        LauncherMode::All => "all",
        LauncherMode::Apps => "apps",
        LauncherMode::Calc => "calc",
        LauncherMode::Clipboard => "clipboard",
        LauncherMode::Web => "web",
        LauncherMode::Wallpapers => "wallpapers",
        LauncherMode::Custom(_) => "all",
    }
}

fn str_to_mode(s: &str) -> LauncherMode {
    match s.trim().to_ascii_lowercase().as_str() {
        "apps" => LauncherMode::Apps,
        "calc" => LauncherMode::Calc,
        "clipboard" | "clip" => LauncherMode::Clipboard,
        "web" => LauncherMode::Web,
        "wallpapers" | "wallpaper" | "wp" => LauncherMode::Wallpapers,
        _ => LauncherMode::All,
    }
}

pub fn toggle_existing(mode: LauncherMode) -> bool {
    let path = socket_path();
    let Ok(mut stream) = StdUnixStream::connect(&path) else {
        return false;
    };
    let msg = format!("toggle {}\n", mode_to_str(mode));
    stream.write_all(msg.as_bytes()).is_ok()
}

pub fn quit_existing() -> bool {
    let path = socket_path();
    let Ok(mut stream) = StdUnixStream::connect(&path) else {
        return false;
    };
    stream.write_all(b"quit\n").is_ok()
}

pub fn bind() -> std::io::Result<UnixListener> {
    let path = socket_path();
    let _ = std::fs::remove_file(&path);
    UnixListener::bind(&path)
}

pub async fn wait_command(listener: &UnixListener) -> Option<IpcCommand> {
    let Ok((mut stream, _)) = listener.accept().await else {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        return None;
    };
    let mut buf = [0u8; 64];
    let n = stream.read(&mut buf).await.unwrap_or(0);
    let raw = std::str::from_utf8(&buf[..n]).unwrap_or("").trim();
    if raw.eq_ignore_ascii_case("quit") {
        Some(IpcCommand::Quit)
    } else if raw.eq_ignore_ascii_case("close") {
        Some(IpcCommand::Toggle(LauncherMode::All))
    } else {
        raw.strip_prefix("toggle")
            .map(|rest| IpcCommand::Toggle(str_to_mode(rest)))
    }
}

pub fn cleanup() {
    let _ = std::fs::remove_file(socket_path());
}
