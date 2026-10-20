use std::path::PathBuf;
use std::sync::OnceLock;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};

pub fn socket_path() -> PathBuf {
    let name = match INSTANCE.get() {
        Some(instance) => format!("daleph-bar-{instance}.sock"),
        None => "daleph-bar.sock".to_string(),
    };
    runtime_dir().join(name)
}

fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

static INSTANCE: OnceLock<String> = OnceLock::new();

pub fn set_instance(name: &str) {
    let _ = INSTANCE.set(name.to_string());
}

const RELOAD_COMMAND: &[u8] = b"reload";

pub async fn send_reload() -> std::io::Result<()> {
    let mut reached = 0;
    for entry in std::fs::read_dir(runtime_dir())?.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !(name.starts_with("daleph-bar") && name.ends_with(".sock")) {
            continue;
        }
        if let Ok(mut stream) = UnixStream::connect(entry.path()).await {
            stream.write_all(RELOAD_COMMAND).await?;
            stream.flush().await?;
            reached += 1;
        }
    }
    if reached == 0 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no running daleph-bar found",
        ));
    }
    Ok(())
}

pub fn bind() -> std::io::Result<UnixListener> {
    let path = socket_path();
    let _ = std::fs::remove_file(&path);
    UnixListener::bind(&path)
}

pub async fn accept_one(listener: &UnixListener) -> std::io::Result<bool> {
    let (mut socket, _addr) = listener.accept().await?;
    let mut buf = [0u8; RELOAD_COMMAND.len()];
    match socket.read_exact(&mut buf).await {
        Ok(_bytes_read) => Ok(buf == *RELOAD_COMMAND),
        Err(_) => Ok(false),
    }
}
