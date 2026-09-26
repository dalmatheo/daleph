use crate::menu::{MenuEntry, MenuKind};
use system_tray::menu::{MenuItem, MenuType, ToggleState, ToggleType};

pub(super) fn entries(items: &[MenuItem]) -> Vec<MenuEntry> {
    let raw = items
        .iter()
        .filter(|item| item.visible)
        .filter_map(convert_menu_item)
        .collect();
    normalize_separators(raw)
}

fn convert_menu_item(item: &MenuItem) -> Option<MenuEntry> {
    let kind = resolve_menu_kind(item);
    let children = entries(&item.submenu);
    let label = strip_mnemonic(item.label.as_deref().unwrap_or_default())
        .trim()
        .to_string();

    if kind != MenuKind::Separator && label.is_empty() && children.is_empty() {
        return None;
    }

    Some(MenuEntry {
        id: item.id,
        label,
        enabled: item.enabled,
        kind,
        children,
    })
}

fn resolve_menu_kind(item: &MenuItem) -> MenuKind {
    if item.menu_type == MenuType::Separator {
        return MenuKind::Separator;
    }
    let on = item.toggle_state == ToggleState::On;
    match item.toggle_type {
        ToggleType::Checkmark => MenuKind::Check(on),
        ToggleType::Radio => MenuKind::Radio(on),
        ToggleType::CannotBeToggled => MenuKind::Item,
    }
}

pub(super) fn normalize_separators(raw: Vec<MenuEntry>) -> Vec<MenuEntry> {
    let mut out: Vec<MenuEntry> = Vec::with_capacity(raw.len());
    for entry in raw {
        let is_sep = entry.kind == MenuKind::Separator;
        let prev_is_sep = matches!(out.last(), Some(prev) if prev.kind == MenuKind::Separator);
        if is_sep && (out.is_empty() || prev_is_sep) {
            continue;
        }
        out.push(entry);
    }
    while matches!(out.last(), Some(last) if last.kind == MenuKind::Separator) {
        out.pop();
    }
    out
}

pub(super) fn strip_mnemonic(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    let mut chars = label.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '_' {
            if chars.peek() == Some(&'_') {
                out.push('_');
                chars.next();
            }
        } else {
            out.push(ch);
        }
    }
    out
}
