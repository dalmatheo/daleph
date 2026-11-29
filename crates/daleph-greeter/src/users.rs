use std::collections::HashSet;
use std::fs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserEntry {
    pub username: String,
    pub display_name: String,
}

pub fn load_human_users() -> Vec<UserEntry> {
    let Ok(raw) = fs::read_to_string("/etc/passwd") else {
        return Vec::new();
    };
    parse_passwd(&raw)
}

pub fn parse_passwd(raw: &str) -> Vec<UserEntry> {
    let mut seen = HashSet::new();
    let mut users: Vec<UserEntry> = raw
        .lines()
        .filter_map(parse_passwd_line)
        .filter(|u| seen.insert(u.username.clone()))
        .collect();
    users.sort_by(|a, b| a.username.cmp(&b.username));
    users
}

fn parse_passwd_line(line: &str) -> Option<UserEntry> {
    let cols: Vec<&str> = line.trim().split(':').collect();
    if cols.len() < 7 {
        return None;
    }
    let uid: u32 = cols[2].parse().ok()?;
    if !(1000..65534).contains(&uid) || is_blocked_shell(cols[6]) {
        return None;
    }
    let username = cols[0].trim();
    if username.is_empty() {
        return None;
    }
    let gecos = cols[4].split(',').next().map(str::trim).unwrap_or("");
    let display_name = if gecos.is_empty() { username } else { gecos }.to_string();
    Some(UserEntry {
        username: username.to_string(),
        display_name,
    })
}

fn is_blocked_shell(shell: &str) -> bool {
    let s = shell.trim();
    s.is_empty()
        || s.ends_with("/nologin")
        || s.ends_with("/false")
        || s == "nologin"
        || s == "false"
}
