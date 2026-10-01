use std::process::{Command, Output, Stdio};

#[derive(Debug, thiserror::Error)]
pub enum WifiError {
    #[error("{0}")]
    InvalidInput(String),
    #[error("NetworkManager (`nmcli`) is unavailable: {0}")]
    Unavailable(String),
    #[error("{0}")]
    CommandFailed(String),
}

pub(super) async fn run_nmcli_async(args: &[&str]) -> Result<String, WifiError> {
    let output = tokio::process::Command::new("nmcli")
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|err| WifiError::Unavailable(err.to_string()))?;

    parse_nmcli_output(output)
}

pub(super) fn run_nmcli(args: &[&str]) -> Result<String, WifiError> {
    let output = Command::new("nmcli")
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .args(args)
        .output()
        .map_err(|err| WifiError::Unavailable(err.to_string()))?;

    parse_nmcli_output(output)
}

pub(super) async fn run_blocking<T, F>(f: F) -> Result<T, WifiError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, WifiError> + Send + 'static,
{
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|err| WifiError::CommandFailed(err.to_string()))?
}

fn parse_nmcli_output(output: Output) -> Result<String, WifiError> {
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }

    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let message = if !stderr.is_empty() {
        clean_nmcli_error(&stderr)
    } else if !stdout.is_empty() {
        clean_nmcli_error(&stdout)
    } else {
        format!("nmcli exited with status {}", output.status)
    };
    Err(WifiError::CommandFailed(message))
}

fn clean_nmcli_error(raw: &str) -> String {
    let first = raw.lines().next().unwrap_or(raw).trim();
    first
        .strip_prefix("Error:")
        .unwrap_or(first)
        .trim()
        .to_string()
}
