use std::io::Write;
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    Suspend,
    Reboot,
    PowerOff,
}

impl PowerAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Suspend => "Suspend",
            Self::Reboot => "Reboot",
            Self::PowerOff => "Power Off",
        }
    }

    pub fn systemctl_arg(self) -> &'static str {
        match self {
            Self::Suspend => "suspend",
            Self::Reboot => "reboot",
            Self::PowerOff => "poweroff",
        }
    }
}

pub fn run_power_action(action: PowerAction) -> Result<(), String> {
    let out = Command::new("systemctl")
        .arg(action.systemctl_arg())
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed to invoke systemctl: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if msg.is_empty() {
            format!("{} failed", action.label())
        } else {
            msg
        })
    }
}

pub fn exit_compositor() {
    let Ok(runtime) = std::env::var("XDG_RUNTIME_DIR") else {
        return;
    };
    let Ok(sig) = std::env::var("HYPRLAND_INSTANCE_SIGNATURE") else {
        return;
    };
    let path = format!("{runtime}/hypr/{sig}/.socket.sock");
    if let Ok(mut stream) = UnixStream::connect(path) {
        let _ = stream.write_all(b"/dispatch exit");
    }
}
