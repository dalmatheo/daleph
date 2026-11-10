use crate::clipboard;
use std::process::{Command, Stdio};

pub(crate) fn run_shell_action(command: &str, copy_output: bool) -> Result<(), String> {
    if copy_output {
        run_shell_and_copy(command)
    } else {
        spawn_detached_shell(command)
    }
}

fn run_shell_and_copy(command: &str) -> Result<(), String> {
    let out = Command::new("sh")
        .args(["-c", command])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("Extension command failed: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !text.is_empty() {
        clipboard::copy_plain_text(&text)?;
    }
    Ok(())
}

fn spawn_detached_shell(command: &str) -> Result<(), String> {
    let mut cmd = Command::new("sh");
    cmd.args(["-c", command])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach_session(&mut cmd);
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Extension command failed: {e}"))
}

pub(crate) fn detach_session(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        unsafe {
            cmd.pre_exec(|| {
                extern "C" {
                    fn setsid() -> i32;
                }
                let _ = setsid();
                Ok(())
            });
        }
    }
    #[cfg(not(unix))]
    let _ = cmd;
}
