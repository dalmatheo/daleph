use super::messages::Message;
use crate::ipc;
use std::time::Duration;

pub(super) fn ipc_command_stream() -> impl futures::Stream<Item = Message> {
    futures::stream::unfold(None, |state: Option<tokio::net::UnixListener>| async move {
        let listener = match state {
            Some(l) => l,
            None => ipc::bind().ok()?,
        };
        loop {
            if let Some(cmd) = ipc::wait_command(&listener).await {
                return Some((Message::Ipc(cmd), Some(listener)));
            }
        }
    })
}

pub(super) async fn sleep_ms(millis: u64) {
    tokio::time::sleep(Duration::from_millis(millis)).await;
}

pub(super) fn trim_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        extern "C" {
            fn malloc_trim(pad: usize) -> i32;
        }
        // SAFETY: `malloc_trim` is thread-safe and takes no pointers.
        unsafe {
            let _ = malloc_trim(0);
        }
    }
}
