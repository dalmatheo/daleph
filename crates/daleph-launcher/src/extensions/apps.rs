use super::Extension;
use crate::apps::DesktopApp;
use crate::{fuzzy, BuiltinIcon, Entry, EntryAction, EntryIcon};
use std::collections::HashMap;

pub struct AppsExtension {
    apps: Vec<DesktopApp>,
    history: HashMap<String, u32>,
}

impl AppsExtension {
    pub fn new(apps: Vec<DesktopApp>, history: HashMap<String, u32>) -> Self {
        Self { apps, history }
    }

    pub fn history_mut(&mut self) -> &mut HashMap<String, u32> {
        &mut self.history
    }

    pub fn set_apps(&mut self, apps: Vec<DesktopApp>) {
        self.apps = apps;
    }

    fn score_app(&self, app: &DesktopApp, trimmed: &str) -> Option<i32> {
        let freq = *self.history.get(&app.id).unwrap_or(&0) as i32;
        if trimmed.is_empty() {
            return Some(freq * 500);
        }
        let s = fuzzy::score_fields(
            trimmed,
            &app.name,
            app.generic_name.as_deref().or(app.comment.as_deref()),
            &app.keywords,
        )?;
        Some(s + freq.min(50) * 60)
    }
}

fn app_icon(app: &DesktopApp) -> EntryIcon {
    if !app.icon_name.is_empty() {
        return EntryIcon::IconName(app.icon_name.clone());
    }
    let builtin = if app.terminal {
        BuiltinIcon::Terminal
    } else {
        BuiltinIcon::App
    };
    EntryIcon::Builtin(builtin)
}

fn build_app_entry(app: &DesktopApp, score: i32) -> Entry {
    Entry {
        id: app.id.clone(),
        title: app.name.clone(),
        subtitle: app.generic_name.clone().or_else(|| app.comment.clone()),
        badge: Some("App".to_string()),
        icon: app_icon(app),
        score,
        action: EntryAction::LaunchDesktop {
            app_id: app.id.clone(),
            exec: app.exec.clone(),
            terminal: app.terminal,
            working_dir: app.working_dir.clone(),
        },
    }
}

impl Extension for AppsExtension {
    fn id(&self) -> &str {
        "apps"
    }

    fn name(&self) -> &str {
        "Apps"
    }

    fn prefix(&self) -> Option<&str> {
        None
    }

    fn query(&self, query: &str, _explicit: bool) -> Vec<Entry> {
        let trimmed = query.trim();
        let mut results: Vec<Entry> = self
            .apps
            .iter()
            .filter_map(|app| Some(build_app_entry(app, self.score_app(app, trimmed)?)))
            .collect();

        results.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });
        results
    }
}
