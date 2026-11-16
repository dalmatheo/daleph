use super::url::{detect_direct_url, url_encode};
use crate::extensions::Extension;
use crate::{BuiltinIcon, Entry, EntryAction, EntryIcon};
use serde::Deserialize;

const DEFAULT_ENGINES: &[(&str, &str, &str)] = &[
    ("Google", "g", "https://www.google.com/search?q={query}"),
    ("DuckDuckGo", "ddg", "https://duckduckgo.com/?q={query}"),
    (
        "YouTube",
        "yt",
        "https://www.youtube.com/results?search_query={query}",
    ),
    (
        "Wikipedia",
        "wiki",
        "https://en.wikipedia.org/wiki/Special:Search?search={query}",
    ),
    ("GitHub", "gh", "https://github.com/search?q={query}"),
    (
        "Arch Wiki",
        "aw",
        "https://wiki.archlinux.org/index.php?search={query}",
    ),
];

#[derive(Debug, Clone, Deserialize)]
pub struct WebEngine {
    pub name: String,
    #[serde(default)]
    pub shortcut: String,
    pub url: String,
}

pub fn default_engines() -> Vec<WebEngine> {
    DEFAULT_ENGINES
        .iter()
        .map(|&(name, shortcut, url)| WebEngine {
            name: name.into(),
            shortcut: shortcut.into(),
            url: url.into(),
        })
        .collect()
}

pub struct WebSearchExtension {
    prefix: String,
    engines: Vec<WebEngine>,
}

impl WebSearchExtension {
    pub fn new(prefix: String, engines: Vec<WebEngine>) -> Self {
        let engines = if engines.is_empty() {
            default_engines()
        } else {
            engines
        };
        Self { prefix, engines }
    }

    fn shortcut_entry(&self, trimmed: &str) -> Option<Entry> {
        let (first, rest) = trimmed.split_once(char::is_whitespace)?;
        let rest = rest.trim();
        if rest.is_empty() {
            return None;
        }
        let engine = self
            .engines
            .iter()
            .find(|e| !e.shortcut.is_empty() && e.shortcut.eq_ignore_ascii_case(first))?;
        let url = engine.url.replace("{query}", &url_encode(rest));
        Some(Entry {
            id: format!("web:shortcut:{}:{}", engine.name, rest),
            title: format!("Search {} for \"{}\"", engine.name, rest),
            subtitle: Some(url.clone()),
            badge: Some(engine.name.clone()),
            icon: EntryIcon::Builtin(BuiltinIcon::Web),
            score: 28_000,
            action: EntryAction::OpenUrl(url),
        })
    }

    fn homepage_entries(&self) -> Vec<Entry> {
        self.engines
            .iter()
            .enumerate()
            .map(|(idx, engine)| build_homepage_entry(idx, engine))
            .collect()
    }

    fn search_entries(&self, trimmed: &str) -> Vec<Entry> {
        let encoded = url_encode(trimmed);
        self.engines
            .iter()
            .enumerate()
            .map(|(idx, engine)| {
                let url = engine.url.replace("{query}", &encoded);
                Entry {
                    id: format!("web:{}:{idx}", engine.name),
                    title: format!("Search {} for \"{}\"", engine.name, trimmed),
                    subtitle: Some(url.clone()),
                    badge: Some(engine.name.clone()),
                    icon: EntryIcon::Builtin(BuiltinIcon::Web),
                    score: 20_000 - idx as i32,
                    action: EntryAction::OpenUrl(url),
                }
            })
            .collect()
    }
}

fn direct_url_entry(trimmed: &str) -> Option<Entry> {
    let url = detect_direct_url(trimmed)?;
    Some(Entry {
        id: format!("web:url:{url}"),
        title: format!("Open {url}"),
        subtitle: Some("Open directly in browser  ·  Enter".into()),
        badge: Some("URL".into()),
        icon: EntryIcon::Builtin(BuiltinIcon::Web),
        score: 30_000,
        action: EntryAction::OpenUrl(url),
    })
}

fn build_homepage_entry(idx: usize, engine: &WebEngine) -> Entry {
    let home = engine.url.split('/').take(3).collect::<Vec<_>>().join("/");
    let sub = if engine.shortcut.is_empty() {
        format!(
            "Type to search on {}  ·  Enter to open homepage",
            engine.name
        )
    } else {
        format!(
            "Type query or `{} <query>`  ·  Enter to open {}",
            engine.shortcut, home
        )
    };
    Entry {
        id: format!("web:home:{idx}"),
        title: engine.name.clone(),
        subtitle: Some(sub),
        badge: Some("Web".into()),
        icon: EntryIcon::Builtin(BuiltinIcon::Web),
        score: 10_000 - idx as i32,
        action: EntryAction::OpenUrl(home),
    }
}

impl Extension for WebSearchExtension {
    fn id(&self) -> &str {
        "web"
    }

    fn name(&self) -> &str {
        "Web"
    }

    fn prefix(&self) -> Option<&str> {
        Some(&self.prefix)
    }

    fn query(&self, raw_query: &str, explicit: bool) -> Vec<Entry> {
        if !explicit {
            return Vec::new();
        }
        let trimmed = raw_query.trim();
        if trimmed.is_empty() {
            return self.homepage_entries();
        }
        let mut results = Vec::new();
        if let Some(entry) = direct_url_entry(trimmed) {
            results.push(entry);
        }
        if let Some(entry) = self.shortcut_entry(trimmed) {
            results.push(entry);
        }
        results.extend(self.search_entries(trimmed));
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_engine_shortcuts_and_all_engines() {
        let ext = WebSearchExtension::new("w".into(), default_engines());
        let res = ext.query("yt rust tutorial", true);
        assert!(res[0].title.contains("YouTube"));
        assert!(res[0].title.contains("rust tutorial"));
    }
}
