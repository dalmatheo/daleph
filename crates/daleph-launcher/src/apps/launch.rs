use crate::actions::detach_session;
use std::path::Path;
use std::process::{Command, Stdio};

const TERMINALS: &[&str] = &[
    "kitty",
    "alacritty",
    "foot",
    "ghostty",
    "wezterm",
    "konsole",
    "xterm",
];

pub(crate) fn parse_exec_args(exec: &str) -> Vec<String> {
    tokenize_exec(exec)
        .into_iter()
        .filter(|tok| !is_field_code(tok))
        .map(|tok| tok.replace("%%", "%"))
        .filter(|tok| !tok.is_empty())
        .collect()
}

fn tokenize_exec(exec: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let (mut in_single, mut in_double) = (false, false);
    let mut chars = exec.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\\' if !in_single => {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            c if c.is_ascii_whitespace() && !in_single && !in_double => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn is_field_code(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() == 2
        && bytes[0] == b'%'
        && matches!(
            bytes[1],
            b'f' | b'F'
                | b'u'
                | b'U'
                | b'd'
                | b'D'
                | b'n'
                | b'N'
                | b'i'
                | b'c'
                | b'k'
                | b'v'
                | b'm'
        )
}

fn find_terminal() -> Option<String> {
    if let Ok(term) = std::env::var("TERMINAL") {
        let trimmed = term.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    TERMINALS.iter().find_map(|&candidate| {
        let found = Command::new("which")
            .arg(candidate)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        found.then(|| candidate.to_string())
    })
}

fn build_launch_command(args: &[String], terminal: bool) -> Result<Command, String> {
    if terminal {
        let term = find_terminal().ok_or_else(|| "No terminal emulator found".to_string())?;
        let mut cmd = Command::new(term);
        cmd.arg("-e").args(args);
        Ok(cmd)
    } else {
        let mut cmd = Command::new(&args[0]);
        cmd.args(&args[1..]);
        Ok(cmd)
    }
}

pub fn launch_desktop(exec: &str, terminal: bool, working_dir: Option<&str>) -> Result<(), String> {
    let args = parse_exec_args(exec);
    if args.is_empty() {
        return Err("Empty Exec command".into());
    }
    let mut cmd = build_launch_command(&args, terminal)?;
    if let Some(dir) = working_dir.filter(|d| Path::new(d).is_dir()) {
        cmd.current_dir(dir);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach_session(&mut cmd);

    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch '{}': {e}", args[0]))
}
