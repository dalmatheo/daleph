use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionType {
    Wayland,
    X11,
}

impl SessionType {
    pub fn as_xdg_str(self) -> &'static str {
        match self {
            Self::Wayland => "wayland",
            Self::X11 => "x11",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Wayland => "Wayland",
            Self::X11 => "X11",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionEntry {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub desktop_names: Option<String>,
    pub session_type: SessionType,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct GreeterState {
    pub last_user: Option<String>,
    pub last_session: Option<String>,
}

impl GreeterState {
    pub fn resolve_path(configured: Option<&str>) -> PathBuf {
        if let Some(raw) = configured.map(str::trim).filter(|s| !s.is_empty()) {
            return crate::config::resolve_path_str(raw);
        }
        let sys_cache = PathBuf::from("/var/cache/daleph-greeter");
        if sys_cache.is_dir() {
            return sys_cache.join("state.json");
        }
        dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("daleph-greeter")
            .join("state.json")
    }

    pub fn load(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        let Some(parent) = path.parent() else {
            return;
        };
        let _ = fs::create_dir_all(parent);
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

pub fn scan_sessions(dirs: &[String]) -> Vec<SessionEntry> {
    let mut sessions = Vec::new();
    let mut seen = HashSet::new();
    for dir_str in dirs {
        let dir = crate::config::resolve_path_str(dir_str);
        let session_type = infer_session_type(&dir);
        collect_dir_sessions(&dir, session_type, &mut seen, &mut sessions);
    }
    sort_sessions(&mut sessions);
    sessions
}

fn infer_session_type(dir: &Path) -> SessionType {
    let text = dir.to_string_lossy();
    if text.contains("xsession") {
        SessionType::X11
    } else {
        SessionType::Wayland
    }
}

fn collect_dir_sessions(
    dir: &Path,
    session_type: SessionType,
    seen: &mut HashSet<String>,
    out: &mut Vec<SessionEntry>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
            continue;
        }
        if let Some(session) = parse_desktop_file(&path, session_type) {
            if seen.insert(session.id.clone()) {
                out.push(session);
            }
        }
    }
}

fn parse_desktop_file(path: &Path, session_type: SessionType) -> Option<SessionEntry> {
    let raw = fs::read_to_string(path).ok()?;
    let id = path.file_stem()?.to_str()?.to_string();
    parse_session_desktop(&id, &raw, session_type)
}

pub(crate) fn parse_session_desktop(
    id: &str,
    raw: &str,
    session_type: SessionType,
) -> Option<SessionEntry> {
    let fields = extract_desktop_entry_kv(raw);
    if fields.get("Hidden").is_some_and(|v| v == "true")
        || fields.get("NoDisplay").is_some_and(|v| v == "true")
    {
        return None;
    }
    let name = fields.get("Name").filter(|s| !s.is_empty())?.to_string();
    let exec = fields.get("Exec").filter(|s| !s.is_empty())?.to_string();
    let desktop_names = fields
        .get("DesktopNames")
        .filter(|s| !s.is_empty())
        .cloned();
    Some(SessionEntry {
        id: id.to_string(),
        name,
        exec,
        desktop_names,
        session_type,
    })
}

fn extract_desktop_entry_kv(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut in_section = false;
    for line in raw.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            in_section = line == "[Desktop Entry]";
            continue;
        }
        if in_section {
            if let Some((k, v)) = line.split_once('=') {
                map.entry(k.trim().to_string())
                    .or_insert_with(|| v.trim().to_string());
            }
        }
    }
    map
}

fn sort_sessions(sessions: &mut [SessionEntry]) {
    sessions.sort_by(|a, b| {
        let a_wl = u8::from(a.session_type != SessionType::Wayland);
        let b_wl = u8::from(b.session_type != SessionType::Wayland);
        a_wl.cmp(&b_wl)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

pub fn shell_split_exec(exec: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in exec.chars() {
        step_shell_char(ch, &mut quote, &mut escaped, &mut cur, &mut args);
    }
    if !cur.is_empty() {
        args.push(cur);
    }
    args
}

fn step_shell_char(
    ch: char,
    quote: &mut Option<char>,
    escaped: &mut bool,
    cur: &mut String,
    args: &mut Vec<String>,
) {
    if *escaped {
        cur.push(ch);
        *escaped = false;
    } else if ch == '\\' && *quote != Some('\'') {
        *escaped = true;
    } else if Some(ch) == *quote {
        *quote = None;
    } else if quote.is_none() && (ch == '\'' || ch == '"') {
        *quote = Some(ch);
    } else if quote.is_none() && ch.is_whitespace() {
        if !cur.is_empty() {
            args.push(std::mem::take(cur));
        }
    } else {
        cur.push(ch);
    }
}

pub fn build_session_env(session: &SessionEntry, extra: &HashMap<String, String>) -> Vec<String> {
    let mut env = vec![format!(
        "XDG_SESSION_TYPE={}",
        session.session_type.as_xdg_str()
    )];
    if let Some(desktops) = session.desktop_names.as_deref() {
        env.push(format!("XDG_CURRENT_DESKTOP={desktops}"));
        if let Some(first) = desktops.split(';').find(|s| !s.is_empty()) {
            env.push(format!("XDG_SESSION_DESKTOP={first}"));
        }
    }
    for (k, v) in extra {
        if !k.trim().is_empty() {
            env.push(format!("{}={v}", k.trim()));
        }
    }
    env
}
