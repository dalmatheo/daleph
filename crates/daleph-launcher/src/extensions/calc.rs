use super::Extension;
use crate::{calc, BuiltinIcon, Entry, EntryAction, EntryIcon};

pub struct CalcExtension {
    prefix: String,
}

impl CalcExtension {
    pub fn new(prefix: String) -> Self {
        Self { prefix }
    }
}

impl Extension for CalcExtension {
    fn id(&self) -> &str {
        "calc"
    }

    fn name(&self) -> &str {
        "Calculator"
    }

    fn prefix(&self) -> Option<&str> {
        Some(&self.prefix)
    }

    fn query(&self, query: &str, explicit: bool) -> Vec<Entry> {
        let Some(res) = calc::evaluate(query, explicit) else {
            return Vec::new();
        };
        vec![Entry {
            id: format!("calc:{}", res.expression),
            title: res.formatted.clone(),
            subtitle: Some(res.detail),
            badge: Some("Calc".to_string()),
            icon: EntryIcon::Builtin(BuiltinIcon::Calc),
            score: 25_000,
            action: EntryAction::CopyText(res.formatted),
        }]
    }
}
