use super::Extension;
use crate::clipboard::ClipItem;
use crate::{fuzzy, BuiltinIcon, Entry, EntryAction, EntryIcon};

pub struct ClipboardExtension {
    prefix: String,
    items: Vec<ClipItem>,
}

impl ClipboardExtension {
    pub fn new(prefix: String, items: Vec<ClipItem>) -> Self {
        Self { prefix, items }
    }

    pub fn set_items(&mut self, items: Vec<ClipItem>) {
        self.items = items;
    }

    pub fn remove_raw_line(&mut self, raw_line: &str) {
        self.items.retain(|i| i.raw_line != raw_line);
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

fn score_clip_item(idx: usize, item: &ClipItem, trimmed: &str) -> Option<i32> {
    if trimmed.is_empty() {
        return Some(10_000 - (idx as i32));
    }
    let s = fuzzy::fuzzy_score(trimmed, &item.preview)?;
    Some(s - (idx as i32))
}

fn format_image_meta(preview: &str) -> &str {
    preview
        .trim_start_matches("[[")
        .trim_end_matches("]]")
        .trim()
        .strip_prefix("binary data")
        .map(str::trim)
        .unwrap_or(preview)
}

fn clip_presentation(item: &ClipItem) -> (String, Option<String>, EntryIcon, &'static str) {
    if item.is_image {
        let meta = format_image_meta(&item.preview);
        let sub = format!(
            "Clipboard #{}  ·  Enter to copy  ·  Shift+Del remove",
            item.id
        );
        let icon = EntryIcon::ClipImage {
            clip_id: item.id.clone(),
            raw_line: item.raw_line.clone(),
        };
        return (format!("Image · {meta}"), Some(sub), icon, "Image");
    }
    let icon = EntryIcon::Builtin(BuiltinIcon::Clipboard);
    if item.is_binary {
        let sub = "Binary data  ·  Enter to copy  ·  Shift+Del remove".to_string();
        return (item.preview.clone(), Some(sub), icon, "Binary");
    }
    let sub = format!(
        "Clipboard #{}  ·  Enter to copy  ·  Shift+Del remove",
        item.id
    );
    (item.preview.clone(), Some(sub), icon, "Clip")
}

fn build_clip_entry(item: &ClipItem, score: i32) -> Entry {
    let (title, subtitle, icon, badge) = clip_presentation(item);
    Entry {
        id: format!("clip:{}", item.id),
        title,
        subtitle,
        badge: Some(badge.to_string()),
        icon,
        score,
        action: EntryAction::CliphistCopy(item.raw_line.clone()),
    }
}

impl Extension for ClipboardExtension {
    fn id(&self) -> &str {
        "clipboard"
    }

    fn name(&self) -> &str {
        "Clipboard"
    }

    fn prefix(&self) -> Option<&str> {
        Some(&self.prefix)
    }

    fn query(&self, query: &str, explicit: bool) -> Vec<Entry> {
        if !explicit {
            return Vec::new();
        }
        let trimmed = query.trim();
        let mut results: Vec<Entry> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(idx, item)| {
                let score = score_clip_item(idx, item, trimmed)?;
                Some(build_clip_entry(item, score))
            })
            .collect();

        results.sort_by_key(|a| std::cmp::Reverse(a.score));
        results
    }
}
