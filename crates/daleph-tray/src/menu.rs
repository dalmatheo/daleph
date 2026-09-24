#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuKind {
    Item,
    Separator,
    Check(bool),
    Radio(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
    pub id: i32,
    pub label: String,
    pub enabled: bool,
    pub kind: MenuKind,
    pub children: Vec<MenuEntry>,
}

impl MenuEntry {
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
}

pub fn entries_at<'a>(root: &'a [MenuEntry], path: &[i32]) -> &'a [MenuEntry] {
    let mut current = root;
    for id in path {
        match current.iter().find(|entry| entry.id == *id) {
            Some(entry) => current = &entry.children,
            None => return &[],
        }
    }
    current
}

pub fn find_entry<'a>(root: &'a [MenuEntry], path: &[i32], id: i32) -> Option<&'a MenuEntry> {
    entries_at(root, path).iter().find(|entry| entry.id == id)
}

pub fn max_level_height(
    entries: &[MenuEntry],
    row_height: u32,
    separator_height: u32,
    row_gap: u32,
) -> u32 {
    let own: u32 = entries
        .iter()
        .map(|entry| match entry.kind {
            MenuKind::Separator => separator_height,
            _ => row_height,
        })
        .sum();
    let gaps = entries.len().saturating_sub(1) as u32 * row_gap;
    let own = own + gaps;

    entries
        .iter()
        .map(|entry| max_level_height(&entry.children, row_height, separator_height, row_gap))
        .fold(own, u32::max)
}

pub fn has_any_submenu(entries: &[MenuEntry]) -> bool {
    entries
        .iter()
        .any(|entry| entry.has_children() || has_any_submenu(&entry.children))
}

pub fn has_any_toggle(entries: &[MenuEntry]) -> bool {
    entries.iter().any(|entry| {
        matches!(entry.kind, MenuKind::Check(_) | MenuKind::Radio(_))
            || has_any_toggle(&entry.children)
    })
}

pub fn longest_label(entries: &[MenuEntry]) -> usize {
    entries
        .iter()
        .map(|entry| {
            entry
                .label
                .chars()
                .count()
                .max(longest_label(&entry.children))
        })
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: i32, label: &str, children: Vec<MenuEntry>) -> MenuEntry {
        MenuEntry {
            id,
            label: label.into(),
            enabled: true,
            kind: MenuKind::Item,
            children,
        }
    }

    fn separator(id: i32) -> MenuEntry {
        MenuEntry {
            id,
            label: String::new(),
            enabled: true,
            kind: MenuKind::Separator,
            children: vec![],
        }
    }

    fn sample() -> Vec<MenuEntry> {
        vec![
            item(1, "Open", vec![]),
            separator(2),
            item(
                3,
                "Status",
                vec![
                    item(4, "Online", vec![]),
                    item(5, "Do not disturb", vec![]),
                    item(6, "Away", vec![]),
                ],
            ),
            item(7, "Quit the application", vec![]),
        ]
    }

    #[test]
    fn navigates_into_submenus() {
        let menu = sample();
        assert_eq!(entries_at(&menu, &[]).len(), 4);
        assert_eq!(entries_at(&menu, &[3]).len(), 3);
        assert!(entries_at(&menu, &[99]).is_empty());
        assert_eq!(
            find_entry(&menu, &[3], 5).map(|e| e.label.as_str()),
            Some("Do not disturb")
        );
        assert!(find_entry(&menu, &[], 5).is_none());
    }

    #[test]
    fn height_is_the_tallest_level() {
        let menu = sample();
        assert_eq!(max_level_height(&menu, 28, 9, 2), 99);
        assert_eq!(max_level_height(&menu, 28, 9, 0), 93);
        assert_eq!(max_level_height(&[], 28, 9, 2), 0);
    }

    #[test]
    fn detects_submenus_and_toggles_recursively() {
        let mut menu = sample();
        assert!(has_any_submenu(&menu));
        assert!(!has_any_toggle(&menu));

        menu[2].children[0].kind = MenuKind::Radio(true);
        assert!(has_any_toggle(&menu));
    }

    #[test]
    fn longest_label_looks_into_submenus() {
        assert_eq!(
            longest_label(&sample()),
            "Quit the application".chars().count()
        );
    }
}
