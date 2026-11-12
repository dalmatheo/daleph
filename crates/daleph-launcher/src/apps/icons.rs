use std::path::{Path, PathBuf};

pub fn resolve_icon_name(icon_name: &str) -> Option<PathBuf> {
    let trimmed = icon_name.trim();
    if trimmed.is_empty() {
        return None;
    }
    let path = Path::new(trimmed);
    if path.is_absolute() && path.is_file() {
        return Some(path.to_path_buf());
    }
    freedesktop_icons::lookup(trimmed)
        .with_size(32)
        .with_cache()
        .find()
        .or_else(|| {
            freedesktop_icons::lookup(trimmed)
                .with_size(48)
                .with_cache()
                .find()
        })
        .or_else(|| find_pixmap_icon(trimmed))
}

fn find_pixmap_icon(name: &str) -> Option<PathBuf> {
    let pixmap = Path::new("/usr/share/pixmaps");
    for ext in ["svg", "png", "xpm"] {
        let candidate = pixmap.join(format!("{name}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}
