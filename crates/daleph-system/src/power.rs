use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    Lock,
    Suspend,
    Logout,
    Reboot,
    Shutdown,
}

impl PowerAction {
    pub fn label(self) -> &'static str {
        match self {
            PowerAction::Lock => "Lock",
            PowerAction::Suspend => "Sleep",
            PowerAction::Logout => "Log out",
            PowerAction::Reboot => "Reboot",
            PowerAction::Shutdown => "Power off",
        }
    }

    pub fn needs_confirmation(self) -> bool {
        matches!(
            self,
            PowerAction::Logout | PowerAction::Reboot | PowerAction::Shutdown
        )
    }

    pub fn confirm_prompt(self) -> &'static str {
        match self {
            PowerAction::Lock => "Lock the screen?",
            PowerAction::Suspend => "Put the computer to sleep?",
            PowerAction::Logout => "Log out of your Hyprland session?",
            PowerAction::Reboot => "Restart the computer now?",
            PowerAction::Shutdown => "Power off the computer now?",
        }
    }
}

fn run_ok(bin: &str, args: &[&str]) -> Result<(), String> {
    let out = Command::new(bin)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to run `{bin}`: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() {
            format!("`{bin}` exited with {}", out.status)
        } else {
            err
        })
    }
}

pub async fn execute(action: PowerAction) -> Result<(), String> {
    tokio::task::spawn_blocking(move || match action {
        PowerAction::Lock => Command::new("hyprlock")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to launch hyprlock: {e}")),
        PowerAction::Suspend => run_ok("systemctl", &["suspend"]),
        PowerAction::Logout => {
            if run_ok("hyprctl", &["dispatch", "exit"]).is_ok() {
                Ok(())
            } else if let Ok(session) = std::env::var("XDG_SESSION_ID") {
                run_ok("loginctl", &["terminate-session", &session])
            } else {
                Err("Could not log out of session".into())
            }
        }
        PowerAction::Reboot => run_ok("systemctl", &["reboot"]),
        PowerAction::Shutdown => run_ok("systemctl", &["poweroff"]),
    })
    .await
    .map_err(|e| e.to_string())?
}
