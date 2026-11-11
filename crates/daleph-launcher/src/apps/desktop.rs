use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DesktopApp {
    pub id: String,
    pub name: String,
    pub generic_name: Option<String>,
    pub comment: Option<String>,
    pub exec: String,
    pub icon_name: String,
    pub terminal: bool,
    pub working_dir: Option<String>,
    pub keywords: Vec<String>,
}

pub(super) fn xdg_app_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(data_home) = dirs::data_local_dir() {
        dirs.push(data_home.join("applications"));
        dirs.push(data_home.join("flatpak/exports/share/applications"));
    }
    if let Ok(data_dirs) = std::env::var("XDG_DATA_DIRS") {
        for part in data_dirs.split(':').filter(|s| !s.is_empty()) {
            dirs.push(PathBuf::from(part).join("applications"));
        }
    }
    for fallback in [
        "/usr/local/share/applications",
        "/usr/share/applications",
        "/var/lib/flatpak/exports/share/applications",
    ] {
        let p = PathBuf::from(fallback);
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    }
    dirs
}

#[derive(Default)]
struct DesktopEntryBuilder {
    entry_type: String,
    name: String,
    generic_name: Option<String>,
    comment: Option<String>,
    exec: String,
    icon: String,
    terminal: bool,
    no_display: bool,
    hidden: bool,
    working_dir: Option<String>,
    keywords: Vec<String>,
}

impl DesktopEntryBuilder {
    fn apply_field(&mut self, key: &str, val: &str) {
        match key {
            "Type" => self.entry_type = val.to_string(),
            "Name" if self.name.is_empty() => self.name = val.to_string(),
            "GenericName" if self.generic_name.is_none() && !val.is_empty() => {
                self.generic_name = Some(val.to_string());
            }
            "Comment" if self.comment.is_none() && !val.is_empty() => {
                self.comment = Some(val.to_string());
            }
            "Exec" if self.exec.is_empty() => self.exec = val.to_string(),
            "Icon" if self.icon.is_empty() => self.icon = val.to_string(),
            "Terminal" => self.terminal = val.eq_ignore_ascii_case("true"),
            "NoDisplay" => self.no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => self.hidden = val.eq_ignore_ascii_case("true"),
            "Path" if !val.is_empty() => self.working_dir = Some(val.to_string()),
            "Keywords" => self.push_keywords(val),
            _ => {}
        }
    }

    fn push_keywords(&mut self, val: &str) {
        self.keywords.extend(
            val.split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
        );
    }

    fn finish(self, id: String) -> Option<DesktopApp> {
        let launchable = self.entry_type == "Application"
            && !self.no_display
            && !self.hidden
            && !self.name.is_empty()
            && !self.exec.is_empty();
        if !launchable {
            return None;
        }
        Some(DesktopApp {
            id,
            name: self.name,
            generic_name: self.generic_name,
            comment: self.comment,
            exec: self.exec,
            icon_name: self.icon,
            terminal: self.terminal,
            working_dir: self.working_dir,
            keywords: self.keywords,
        })
    }
}

pub(super) fn parse_desktop_file(id: String, raw: &str) -> Option<DesktopApp> {
    let mut in_desktop_entry = false;
    let mut builder = DesktopEntryBuilder::default();

    for line in raw.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        if let Some((key, val)) = line.split_once('=') {
            builder.apply_field(key.trim(), val.trim());
        }
    }

    builder.finish(id)
}

pub(super) fn scan_desktop_apps_in(dirs: &[PathBuf]) -> Vec<DesktopApp> {
    let mut seen_ids = HashSet::new();
    let mut apps = Vec::new();
    for dir in dirs {
        scan_dir(dir, &mut seen_ids, &mut apps);
    }
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps
}

fn scan_dir(dir: &Path, seen_ids: &mut HashSet<String>, apps: &mut Vec<DesktopApp>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !seen_ids.insert(file_name.to_string()) {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        if let Some(app) = parse_desktop_file(file_name.to_string(), &raw) {
            apps.push(app);
        }
    }
}
