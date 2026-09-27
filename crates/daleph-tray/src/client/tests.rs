use super::menu::{normalize_separators, strip_mnemonic};
use crate::menu::{MenuEntry, MenuKind};

#[test]
fn strips_dbusmenu_mnemonics() {
    assert_eq!(strip_mnemonic("_Quit"), "Quit");
    assert_eq!(strip_mnemonic("Show _Window"), "Show Window");
    assert_eq!(strip_mnemonic("foo__bar"), "foo_bar");
    assert_eq!(strip_mnemonic("Plain label"), "Plain label");
}

#[test]
fn normalizes_redundant_separators() {
    let sep = |id| MenuEntry {
        id,
        label: String::new(),
        enabled: true,
        kind: MenuKind::Separator,
        children: vec![],
    };
    let row = |id, label: &str| MenuEntry {
        id,
        label: label.into(),
        enabled: true,
        kind: MenuKind::Item,
        children: vec![],
    };

    let cleaned = normalize_separators(vec![
        sep(1),
        row(2, "Open"),
        sep(3),
        sep(4),
        row(5, "Quit"),
        sep(6),
    ]);
    let ids: Vec<i32> = cleaned.iter().map(|e| e.id).collect();
    assert_eq!(ids, vec![2, 3, 5]);
    assert!(normalize_separators(vec![sep(1), sep(2)]).is_empty());
}
