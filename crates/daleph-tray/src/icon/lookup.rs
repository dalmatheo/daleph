use super::TARGET_SIZE;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

const SUPPORTED_EXTENSIONS: &[&str] = &["svg", "png", "jpg", "jpeg", "webp", "gif", "bmp", "ico"];

type IconLookupCache = HashMap<(String, Option<String>), Option<PathBuf>>;

pub(super) fn is_supported_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            SUPPORTED_EXTENSIONS
                .iter()
                .any(|ok| ext.eq_ignore_ascii_case(ok))
        })
}

pub(super) fn resolve_in_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }
    find_direct_in_dir(dir, name).or_else(|| walk_icon_dir(dir, name))
}

fn find_direct_in_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(name);
    if exact.is_file() && is_supported_extension(&exact) {
        return Some(exact);
    }
    for extension in ["svg", "png", "jpg", "jpeg", "webp", "ico"] {
        let candidate = dir.join(format!("{name}.{extension}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn walk_icon_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    const MAX_DEPTH: usize = 4;
    const MAX_DIRS: usize = 256;

    let mut queue = VecDeque::from([(dir.to_path_buf(), 0usize)]);
    let mut visited = 0usize;

    while let Some((current, depth)) = queue.pop_front() {
        if depth >= MAX_DEPTH || visited >= MAX_DIRS {
            continue;
        }
        visited += 1;
        if let Some(found) = scan_dir_level(&current, name, depth, &mut queue) {
            return Some(found);
        }
    }
    None
}

fn scan_dir_level(
    dir: &Path,
    name: &str,
    depth: usize,
    queue: &mut VecDeque<(PathBuf, usize)>,
) -> Option<PathBuf> {
    let read_dir = std::fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            subdirs.push(path);
        } else if path.is_file() && is_supported_extension(&path) && matches_icon_name(&path, name)
        {
            return Some(path);
        }
    }
    subdirs.sort();
    for subdir in subdirs {
        queue.push_back((subdir, depth + 1));
    }
    None
}

fn matches_icon_name(path: &Path, name: &str) -> bool {
    path.file_stem().and_then(|s| s.to_str()) == Some(name)
        || path.file_name().and_then(|s| s.to_str()) == Some(name)
}

pub fn resolve_icon_name(name: &str) -> Option<PathBuf> {
    resolve_name(name, None)
}

pub(super) fn resolve_name(name: &str, theme_path: Option<&str>) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }

    let path = Path::new(name);
    if path.is_absolute() {
        return (path.is_file() && is_supported_extension(path)).then(|| path.to_path_buf());
    }

    let key = (
        name.to_string(),
        theme_path.filter(|d| !d.is_empty()).map(str::to_string),
    );
    if let Some(hit) = cache_get(&key) {
        return hit;
    }

    let resolved = resolve_name_uncached(name, key.1.as_deref());
    cache_insert(key, resolved.clone());
    resolved
}

fn lookup_cache() -> &'static Mutex<IconLookupCache> {
    static CACHE: OnceLock<Mutex<IconLookupCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cache_get(key: &(String, Option<String>)) -> Option<Option<PathBuf>> {
    let guard = lookup_cache().lock().ok()?;
    let hit = guard.get(key)?;
    hit.as_ref()
        .is_none_or(|p| p.is_file())
        .then(|| hit.clone())
}

fn cache_insert(key: (String, Option<String>), value: Option<PathBuf>) {
    if let Ok(mut guard) = lookup_cache().lock() {
        if guard.len() >= 256 {
            guard.clear();
        }
        guard.insert(key, value);
    }
}

const PRIMARY_SIZES: &[Option<u16>] = &[
    Some(TARGET_SIZE),
    Some(24),
    Some(22),
    Some(48),
    Some(64),
    Some(16),
    None,
];
const FALLBACK_SIZES: &[Option<u16>] = &[Some(TARGET_SIZE), Some(24), Some(48), None];

fn resolve_name_uncached(name: &str, theme_path: Option<&str>) -> Option<PathBuf> {
    if let Some(found) = theme_path.and_then(|dir| resolve_in_dir(Path::new(dir), name)) {
        return Some(found);
    }

    static GTK_THEME: OnceLock<Option<String>> = OnceLock::new();
    let theme = GTK_THEME.get_or_init(freedesktop_icons::default_theme_gtk);
    if let Some(found) = lookup_in_sizes(name, theme.as_deref(), PRIMARY_SIZES) {
        return Some(found);
    }
    if theme.is_some() {
        return lookup_in_sizes(name, None, FALLBACK_SIZES);
    }
    None
}

fn lookup_in_sizes(name: &str, theme: Option<&str>, sizes: &[Option<u16>]) -> Option<PathBuf> {
    sizes
        .iter()
        .find_map(|&size| find_in_theme(name, size, theme))
}

fn find_in_theme(name: &str, size: Option<u16>, theme: Option<&str>) -> Option<PathBuf> {
    let mut lookup = freedesktop_icons::lookup(name).with_cache();
    if let Some(size) = size {
        lookup = lookup.with_size(size);
    }
    if let Some(theme) = theme {
        lookup = lookup.with_theme(theme);
    }
    lookup.find().filter(|path| is_supported_extension(path))
}
