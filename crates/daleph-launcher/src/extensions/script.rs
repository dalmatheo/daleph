use super::config::CustomExtensionConfig;
use super::Extension;
use crate::{fuzzy, BuiltinIcon, Entry, EntryAction, EntryIcon};
use std::process::{Command, Stdio};

struct CachedItem {
    title: String,
    subtitle: Option<String>,
    value: String,
}

pub struct ScriptExtension {
    config: CustomExtensionConfig,
    cached_items: Vec<CachedItem>,
}

impl ScriptExtension {
    pub fn load(config: CustomExtensionConfig) -> Self {
        let cached_items = config
            .list_command
            .as_deref()
            .map(run_list_command)
            .unwrap_or_default();
        Self {
            config,
            cached_items,
        }
    }

    pub fn config(&self) -> &CustomExtensionConfig {
        &self.config
    }

    fn badge_label(&self) -> String {
        self.config
            .badge
            .clone()
            .unwrap_or_else(|| self.config.name.clone())
    }

    fn query_direct(&self, trimmed: &str, badge: String) -> Vec<Entry> {
        if trimmed.is_empty() {
            return Vec::new();
        }
        let shell_cmd = expand_shell_template(&self.config.exec_command, trimmed, trimmed, trimmed);
        vec![Entry {
            id: format!("ext:{}:{}", self.config.id, trimmed),
            title: format!("{}: {trimmed}", self.config.name),
            subtitle: Some("Enter to run".to_string()),
            badge: Some(badge),
            icon: EntryIcon::Builtin(BuiltinIcon::Extension),
            score: 20_000,
            action: EntryAction::RunShell {
                command: shell_cmd,
                copy_output: self.config.copy_output,
            },
        }]
    }

    fn build_cached_entry(
        &self,
        idx: usize,
        item: &CachedItem,
        trimmed: &str,
        badge: &str,
    ) -> Option<Entry> {
        let score = score_cached_item(idx, item, trimmed)?;
        let shell_cmd =
            expand_shell_template(&self.config.exec_command, trimmed, &item.title, &item.value);
        Some(Entry {
            id: format!("ext:{}:{idx}", self.config.id),
            title: item.title.clone(),
            subtitle: item.subtitle.clone(),
            badge: Some(badge.to_string()),
            icon: EntryIcon::Builtin(BuiltinIcon::Extension),
            score,
            action: EntryAction::RunShell {
                command: shell_cmd,
                copy_output: self.config.copy_output,
            },
        })
    }

    fn query_cached(&self, trimmed: &str, badge: &str) -> Vec<Entry> {
        let mut out: Vec<Entry> = self
            .cached_items
            .iter()
            .enumerate()
            .filter_map(|(idx, item)| self.build_cached_entry(idx, item, trimmed, badge))
            .collect();
        out.sort_by_key(|a| std::cmp::Reverse(a.score));
        out
    }
}

fn score_cached_item(idx: usize, item: &CachedItem, trimmed: &str) -> Option<i32> {
    if trimmed.is_empty() {
        return Some(10_000 - idx as i32);
    }
    fuzzy::score_fields(trimmed, &item.title, item.subtitle.as_deref(), &[])
}

fn run_list_command(cmd: &str) -> Vec<CachedItem> {
    let Ok(out) = Command::new("sh")
        .args(["-c", cmd])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_cached_line)
        .collect()
}

fn parse_cached_line(line: &str) -> CachedItem {
    let mut parts = line.split('\t');
    let title = parts.next().unwrap_or("").trim().to_string();
    let second = parts.next().map(str::trim).filter(|s| !s.is_empty());
    let third = parts.next().map(str::trim).filter(|s| !s.is_empty());
    let (subtitle, value) = match (second, third) {
        (Some(sub), Some(val)) => (Some(sub.to_string()), val.to_string()),
        (Some(val), None) => (None, val.to_string()),
        _ => (None, title.clone()),
    };
    CachedItem {
        title,
        subtitle,
        value,
    }
}

fn expand_shell_template(template: &str, query: &str, title: &str, value: &str) -> String {
    template
        .replace("{query}", query)
        .replace("{title}", title)
        .replace("{value}", value)
}

impl Extension for ScriptExtension {
    fn id(&self) -> &str {
        &self.config.id
    }

    fn name(&self) -> &str {
        &self.config.name
    }

    fn prefix(&self) -> Option<&str> {
        Some(&self.config.prefix)
    }

    fn query(&self, query: &str, explicit: bool) -> Vec<Entry> {
        if !explicit {
            return Vec::new();
        }
        let badge = self.badge_label();
        let trimmed = query.trim();
        if self.config.list_command.is_none() {
            self.query_direct(trimmed, badge)
        } else {
            self.query_cached(trimmed, &badge)
        }
    }
}
