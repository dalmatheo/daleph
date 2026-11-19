mod apps;
mod calc;
mod clipboard;
mod config;
mod script;

use crate::Entry;

pub use apps::AppsExtension;
pub use calc::CalcExtension;
pub use clipboard::ClipboardExtension;
pub use config::{CustomExtensionConfig, LauncherConfig};
pub use script::ScriptExtension;

pub trait Extension: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn prefix(&self) -> Option<&str>;
    fn query(&self, query: &str, explicit: bool) -> Vec<Entry>;
}

pub(crate) fn query_calc_mode(calc: Option<&CalcExtension>, raw_input: &str) -> Vec<Entry> {
    let Some(calc) = calc else {
        return Vec::new();
    };
    let expr = calc
        .prefix()
        .and_then(|p| raw_input.trim_start().strip_prefix(p))
        .unwrap_or(raw_input);
    calc.query(expr, true)
}

pub(crate) fn query_word_ext<E: Extension>(ext: Option<&E>, raw_input: &str) -> Vec<Entry> {
    let Some(ext) = ext else {
        return Vec::new();
    };
    let q = ext
        .prefix()
        .and_then(|p| strip_prefix_word(raw_input, p))
        .unwrap_or(raw_input);
    ext.query(q, true)
}

pub(crate) fn match_char_prefix<E: Extension>(
    ext: Option<&E>,
    trimmed: &str,
) -> Option<Vec<Entry>> {
    let ext = ext?;
    let prefix = ext.prefix().filter(|p| !p.is_empty())?;
    trimmed
        .strip_prefix(prefix)
        .map(|rest| ext.query(rest, true))
}

pub(crate) fn match_word_prefix<E: Extension>(
    ext: Option<&E>,
    trimmed: &str,
) -> Option<Vec<Entry>> {
    let ext = ext?;
    let prefix = ext.prefix().filter(|p| !p.is_empty())?;
    strip_prefix_word(trimmed, prefix).map(|rest| ext.query(rest, true))
}

pub(crate) fn strip_prefix_word<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    let trimmed = input.trim_start();
    if prefix.ends_with(|c: char| !c.is_alphanumeric()) {
        return trimmed.strip_prefix(prefix);
    }
    if trimmed == prefix {
        return Some("");
    }
    let rest = trimmed.strip_prefix(prefix)?;
    rest.starts_with(char::is_whitespace)
        .then(|| rest.trim_start())
}
